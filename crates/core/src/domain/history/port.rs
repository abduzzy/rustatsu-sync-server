use async_trait::async_trait;

use crate::domain::{
    error::DomainError,
    history::model::{History, HistorySyncData},
};

/// Read-side history repository.
#[async_trait]
pub trait HistoryRepository: Send + Sync {
    async fn list_by_user_id(&self, user_id: i64) -> Result<Vec<History>, DomainError>;
}

/// Atomic-sync port: all writes for one history sync run inside a single
/// transaction.
#[async_trait]
pub trait HistorySyncRepository: Send + Sync {
    async fn sync_all(&self, user_id: i64, data: HistorySyncData) -> Result<(), DomainError>;
}
