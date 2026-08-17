use async_trait::async_trait;

use crate::domain::{
    backup::model::{BackupData, ImportChanges},
    error::DomainError,
};

/// Reads and writes backup files. Both calls are CPU-bound and block.
pub trait BackupFile: Send + Sync {
    fn encode(&self, data: BackupData) -> Result<Vec<u8>, DomainError>;
    fn decode(&self, user_id: i64, file: &[u8]) -> Result<BackupData, DomainError>;
}

#[async_trait]
pub trait BackupRepository: Send + Sync {
    /// Merges `changes` in one transaction. Never deletes, never overwrites
    /// newer history, and never changes manga that already exist.
    async fn import(&self, changes: ImportChanges, now: i64) -> Result<(), DomainError>;
}
