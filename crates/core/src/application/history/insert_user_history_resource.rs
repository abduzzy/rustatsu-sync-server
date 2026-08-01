use std::sync::Arc;

use crate::application::{
    error::ApplicationError, history::model::HistoryResourceInput, sync::collect_sync_assets,
};
use crate::domain::history::{model::HistorySyncData, port::HistorySyncRepository};
use tracing::{Level, instrument};

pub struct InsertUserHistoryResourceUseCase {
    pub history_sync_repository: Arc<dyn HistorySyncRepository>,
}

impl InsertUserHistoryResourceUseCase {
    #[instrument(name = "usecase::insert_user_history_resource", skip_all, fields(user_id = %user_id), level = Level::DEBUG, err(level = Level::ERROR))]
    pub async fn execute(
        &self,
        user_id: i64,
        data: HistoryResourceInput,
    ) -> Result<(), ApplicationError> {
        let (manga, tags, manga_tags) = collect_sync_assets(data.manga, data.tags, data.manga_tags);
        let history = data
            .history
            .into_iter()
            .map(|history_dto| history_dto.to_history(user_id))
            .collect();

        // All writes for this sync run in a single atomic transaction.
        self.history_sync_repository
            .sync_all(
                user_id,
                HistorySyncData {
                    manga,
                    tags,
                    manga_tags,
                    history,
                    sync_time: data.sync_time,
                },
            )
            .await?;

        Ok(())
    }
}
