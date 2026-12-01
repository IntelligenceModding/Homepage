FROM rust:1.100-slim-trixie AS builder
WORKDIR /app

# Cache dependency compilation separately from application source
COPY Cargo.toml Cargo.lock ./
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    mkdir -p src && echo "fn main() {}" > src/main.rs \
    && cargo build --release --locked \
    && rm -rf src

# Build the actual release binary and prepare runtime directories
COPY src ./src
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    touch src/main.rs \
    && cargo build --release --locked \
    && install -Dm755 /app/target/release/intelligence-homepage /out/intelligence-homepage \
    && install -dm755 -o 10001 -g 10001 /out/app/storage

FROM gcr.io/distroless/cc-debian13 AS runtime

WORKDIR /app

COPY --from=builder --chown=10001:10001 /out/app /app
COPY --from=builder /out/intelligence-homepage /usr/local/bin/intelligence-homepage

USER 10001:10001

ENV BIND_ADDR=0.0.0.0:6969 \
    FILE_PATH=/app/storage \
    RUST_LOG=info

EXPOSE 6969
VOLUME ["/app/storage"]

ENTRYPOINT ["/usr/local/bin/intelligence-homepage"]
