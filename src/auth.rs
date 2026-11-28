use std::future::Future;
use std::pin::Pin;
use std::time::SystemTime;

use actix_web::dev::Payload;
use actix_web::web::{Data, Json};
use actix_web::{error, get, post, web, Error, FromRequest, HttpRequest, HttpResponse, Scope};
use actix_web_httpauth::extractors::bearer::BearerAuth;
use jsonwebtoken::{
    decode, encode, errors::Result as JwtResult, Algorithm, DecodingKey, EncodingKey,
    Header as JwtHeader, Validation,
};
use log::error;
use serde::{Deserialize, Serialize};

use crate::definitions::{record_id_key_to_string, PublicUser, User};
use crate::storage::database_manager::DatabaseManager;

const JWT_EXPIRY_SECONDS: usize = 30 * 24 * 60 * 60; // 30 days

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    exp: usize,
    iat: usize,
    iss: String,
    sub: String,
}

#[derive(Clone)]
pub(crate) struct AuthManager {
    algorithm: Algorithm,
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
}

impl AuthManager {
    pub(crate) fn new(
        algorithm: Algorithm,
        encoding_key: EncodingKey,
        decoding_key: DecodingKey,
    ) -> Self {
        Self {
            algorithm,
            encoding_key,
            decoding_key,
        }
    }

    fn create_token(&self, claims: &Claims) -> JwtResult<String> {
        encode(&JwtHeader::new(self.algorithm), claims, &self.encoding_key)
    }

    fn validate_token(&self, token: &str) -> JwtResult<Claims> {
        Ok(decode::<Claims>(token, &self.decoding_key, &Validation::new(self.algorithm))?.claims)
    }
}

/// Actix-Web extractor for any authenticated user.
impl FromRequest for User {
    type Error = Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let Some(auth_manager) = req.app_data::<Data<AuthManager>>().cloned() else {
            return Box::pin(async { Err(error::ErrorInternalServerError("AuthManager missing")) });
        };
        let Some(database_manager) = req.app_data::<Data<DatabaseManager>>().cloned() else {
            return Box::pin(async {
                Err(error::ErrorInternalServerError("DatabaseManager missing"))
            });
        };
        let req = req.clone();

        Box::pin(async move {
            let auth = BearerAuth::from_request(&req, &mut Payload::None)
                .await
                .map_err(|_| error::ErrorUnauthorized("Missing or invalid bearer token"))?;

            let claims = auth_manager
                .validate_token(auth.token())
                .map_err(|_| error::ErrorUnauthorized("Invalid token"))?;

            match database_manager.fetch_user(claims.sub).await {
                Ok(Some(user)) => Ok(user),
                Ok(None) => Err(error::ErrorUnauthorized("User not found")),
                Err(err) => {
                    error!("Failed to fetch user from database: {err}");
                    Err(error::ErrorUnauthorized("Failed to fetch user from database"))
                }
            }
        })
    }
}

/// Actix-Web extractor enforcing administrator privileges (`user.admin == true`).
pub struct AdminUser(pub User);

impl FromRequest for AdminUser {
    type Error = Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, payload: &mut Payload) -> Self::Future {
        let fut = User::from_request(req, payload);
        Box::pin(async move {
            let user = fut.await?;
            if user.admin {
                Ok(Self(user))
            } else {
                Err(error::ErrorForbidden("Admin privileges required"))
            }
        })
    }
}

#[derive(Deserialize)]
struct LoginCredentials {
    username: String,
    password: String,
}

#[derive(Serialize)]
struct LoginResponse {
    token: String,
    user: PublicUser,
}

pub fn auth_service() -> Scope {
    web::scope("/api/v1/auth")
        .service(auth_me)
        .service(auth_login)
}

#[post("/login")]
async fn auth_login(
    login_credentials: Json<LoginCredentials>,
    database_manager: Data<DatabaseManager>,
    auth_manager: Data<AuthManager>,
) -> Result<HttpResponse, Error> {
    let found = database_manager
        .fetch_user(login_credentials.username.clone())
        .await
        .map_err(|err| {
            error!("Failed to query user on login: {err}");
            error::ErrorInternalServerError("Failed to fetch user from database")
        })?;

    let Some(user) = found else {
        return Err(error::ErrorUnauthorized("Invalid credentials"));
    };

    if !user.validate_password(&login_credentials.password) {
        return Err(error::ErrorUnauthorized("Invalid credentials"));
    }

    let iat = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(|_| error::ErrorInternalServerError("System clock error"))?
        .as_secs() as usize;

    let claims = Claims {
        exp: iat + JWT_EXPIRY_SECONDS,
        iat,
        iss: "intelligence".to_string(),
        sub: record_id_key_to_string(&user.id.key),
    };

    let token = auth_manager.create_token(&claims).map_err(|err| {
        error!("Failed to create JWT token: {err}");
        error::ErrorInternalServerError("Failed to create token")
    })?;

    Ok(HttpResponse::Ok().json(LoginResponse {
        token,
        user: PublicUser::from(user),
    }))
}

#[get("/me")]
async fn auth_me(user: User) -> Result<HttpResponse, Error> {
    Ok(HttpResponse::Ok().json(PublicUser::from(user)))
}
