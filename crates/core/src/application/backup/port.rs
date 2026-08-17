use async_trait::async_trait;

use crate::application::{
    backup::model::{ExportedBackup, ImportSummary},
    error::ApplicationError,
};

#[async_trait]
pub trait BackupService: Send + Sync {
    async fn export(&self, user_id: i64) -> Result<ExportedBackup, ApplicationError>;
    /// Works out what [`Self::import`] would do. Writes nothing.
    async fn preview(&self, user_id: i64, file: Vec<u8>)
    -> Result<ImportSummary, ApplicationError>;
    async fn import(&self, user_id: i64, file: Vec<u8>) -> Result<ImportSummary, ApplicationError>;
}
