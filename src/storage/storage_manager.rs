use std::error::Error;
use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use bytes::Bytes;

pub type StorageError = Box<dyn Error + Send + Sync>;
pub type StorageResult<T> = Result<T, StorageError>;

#[async_trait]
pub trait StorageTrait: Send + Sync {
    async fn get(&self, path: &Path) -> StorageResult<Option<Bytes>>;
    async fn put(&self, path: &Path, data: &[u8]) -> StorageResult<()>;
    async fn delete(&self, path: &Path) -> StorageResult<()>;
    #[allow(dead_code)]
    async fn size(&self, path: &Path) -> StorageResult<Option<u64>>;
    #[allow(dead_code)]
    async fn get_files(&self, path: &Path) -> StorageResult<Option<Vec<String>>>;
}

#[derive(Clone)]
pub struct StorageManager {
    storage: Arc<dyn StorageTrait>,
}

impl StorageManager {
    pub fn new(storage: Arc<dyn StorageTrait>) -> Self {
        Self { storage }
    }

    /// Retrieve a file from relative `path` inside the configured storage root.
    pub async fn get(&self, path: &Path) -> StorageResult<Option<Bytes>> {
        self.storage.get(path).await
    }

    /// Write `data` to relative `path` inside the configured storage root.
    pub async fn put(&self, path: &Path, data: &[u8]) -> StorageResult<()> {
        self.storage.put(path, data).await
    }

    /// Delete a file at relative `path` inside the configured storage root.
    pub async fn delete(&self, path: &Path) -> StorageResult<()> {
        self.storage.delete(path).await
    }

    #[allow(dead_code)]
    pub async fn size(&self, path: &Path) -> StorageResult<Option<u64>> {
        self.storage.size(path).await
    }

    #[allow(dead_code)]
    pub async fn get_files(&self, path: &Path) -> StorageResult<Option<Vec<String>>> {
        self.storage.get_files(path).await
    }
}
