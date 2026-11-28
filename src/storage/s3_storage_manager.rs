use std::env;
use std::io::{Error as IoError, ErrorKind};
use std::path::{Component, Path, PathBuf};

use async_trait::async_trait;
use bytes::Bytes;
use log::info;
use tokio::fs;

use crate::storage::storage_manager::{StorageResult, StorageTrait};

/// Local filesystem implementation of [`StorageTrait`] (ready to swap for S3 object storage).
pub struct S3SystemStorage {
    base_dir: PathBuf,
}

impl S3SystemStorage {
    pub fn new(base_dir: impl AsRef<Path>) -> Self {
        let absolute_base_dir = env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("/"))
            .join(base_dir.as_ref());
        info!("Base storage dir is: {}", absolute_base_dir.display());

        Self {
            base_dir: absolute_base_dir,
        }
    }

    fn resolve_safe_path(&self, path: &Path) -> StorageResult<PathBuf> {
        let mut clean = PathBuf::new();
        for component in path.components() {
            match component {
                Component::Normal(part) => clean.push(part),
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(Box::new(IoError::new(
                        ErrorKind::InvalidInput,
                        "invalid storage path",
                    )));
                }
            }
        }
        Ok(self.base_dir.join(clean))
    }
}

#[async_trait]
impl StorageTrait for S3SystemStorage {
    async fn get(&self, path: &Path) -> StorageResult<Option<Bytes>> {
        let full_path = self.resolve_safe_path(path)?;
        match fs::read(full_path).await {
            Ok(data) => Ok(Some(Bytes::from(data))),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
            Err(err) => Err(Box::new(err)),
        }
    }

    async fn put(&self, path: &Path, data: &[u8]) -> StorageResult<()> {
        info!("Writing {}", path.display());
        let full_path = self.resolve_safe_path(path)?;
        if let Some(parent_dir) = full_path.parent() {
            fs::create_dir_all(parent_dir).await?;
        }
        fs::write(full_path, data).await?;
        Ok(())
    }

    async fn delete(&self, path: &Path) -> StorageResult<()> {
        let full_path = self.resolve_safe_path(path)?;
        fs::remove_file(full_path).await?;
        Ok(())
    }

    async fn size(&self, path: &Path) -> StorageResult<Option<u64>> {
        let full_path = self.resolve_safe_path(path)?;
        if !fs::try_exists(&full_path).await.unwrap_or(false) {
            return Ok(None);
        }

        let mut total_size: u64 = 0;
        let mut stack = vec![full_path];
        while let Some(dir) = stack.pop() {
            let mut entries = fs::read_dir(dir).await?;
            while let Some(entry) = entries.next_entry().await? {
                let metadata = entry.metadata().await?;
                if metadata.is_file() {
                    total_size += metadata.len();
                } else if metadata.is_dir() {
                    stack.push(entry.path());
                }
            }
        }

        Ok(Some(total_size))
    }

    async fn get_files(&self, path: &Path) -> StorageResult<Option<Vec<String>>> {
        let full_path = self.resolve_safe_path(path)?;
        let mut entries = match fs::read_dir(full_path).await {
            Ok(dir) => dir,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(Box::new(err)),
        };

        let mut files = Vec::new();
        while let Some(entry) = entries.next_entry().await? {
            if let Some(name) = entry.file_name().to_str() {
                files.push(name.to_string());
            }
        }

        Ok(Some(files))
    }
}
