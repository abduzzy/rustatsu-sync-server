use async_trait::async_trait;

use crate::application::{
    error::ApplicationError,
    history::{
        get_user_history_resource::GetUserHistoryResourceUseCase,
        insert_user_history_resource::InsertUserHistoryResourceUseCase,
        model::{HistoryResourceInput, HistoryResourceOutput},
    },
};

#[async_trait]
pub trait HistorySyncService: Send + Sync {
    async fn get(&self, user_id: i64) -> Result<HistoryResourceOutput, ApplicationError>;

    async fn insert(
        &self,
        user_id: i64,
        data: HistoryResourceInput,
    ) -> Result<(), ApplicationError>;
}

/// Composite inbound-port implementation: delegates to the concrete usecases.
pub struct HistorySyncServiceImpl {
    pub insert_user_history_resource_use_case: InsertUserHistoryResourceUseCase,
    pub get_user_history_resource_use_case: GetUserHistoryResourceUseCase,
}

#[async_trait]
impl HistorySyncService for HistorySyncServiceImpl {
    async fn get(&self, user_id: i64) -> Result<HistoryResourceOutput, ApplicationError> {
        self.get_user_history_resource_use_case
            .execute(user_id)
            .await
    }

    async fn insert(
        &self,
        user_id: i64,
        data: HistoryResourceInput,
    ) -> Result<(), ApplicationError> {
        self.insert_user_history_resource_use_case
            .execute(user_id, data)
            .await
    }
}
