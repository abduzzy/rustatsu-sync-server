use std::sync::Arc;

use crate::application::{
    error::ApplicationError,
    history::model::{HistoryDto, HistoryResourceOutput},
    manga::model::MangaDto,
    tag::model::fetch_manga_tags,
};
use crate::domain::{
    history::port::HistoryRepository, manga::port::MangaRepository, tag::port::TagRepository,
    user::port::UserRepository,
};
use tracing::{Level, instrument};

pub struct GetUserHistoryResourceUseCase {
    pub manga_repository: Arc<dyn MangaRepository>,
    pub tag_repository: Arc<dyn TagRepository>,
    pub history_repository: Arc<dyn HistoryRepository>,
    pub user_repository: Arc<dyn UserRepository>,
}

impl GetUserHistoryResourceUseCase {
    #[instrument(name = "usecase::get_user_history_resource", skip_all, fields(user_id = %user_id), level = Level::DEBUG, err(level = Level::ERROR))]
    pub async fn execute(&self, user_id: i64) -> Result<HistoryResourceOutput, ApplicationError> {
        let user = self.user_repository.get_by_id(user_id).await?.ok_or(
            ApplicationError::ResourceNotFound(format!("user {} is missing", user_id)),
        )?;

        let history: Vec<HistoryDto> = self
            .history_repository
            .list_by_user_id(user_id)
            .await?
            .into_iter()
            .map(Into::into)
            .collect();

        if history.is_empty() {
            return Ok(HistoryResourceOutput {
                manga: Vec::new(),
                manga_tags: Vec::new(),
                history,
                sync_time: user
                    .history_sync_timestamp
                    .unwrap_or(chrono::Utc::now().timestamp_millis()),
            });
        }

        let manga_ids: Vec<i64> = history.iter().map(|item| item.manga_id).collect();
        let manga: Vec<MangaDto> = self
            .manga_repository
            .list_by_ids(&manga_ids)
            .await?
            .into_iter()
            .map(Into::into)
            .collect();
        let manga_tags = fetch_manga_tags(&self.tag_repository, &manga_ids).await?;

        Ok(HistoryResourceOutput {
            manga,
            manga_tags,
            history,
            sync_time: user
                .history_sync_timestamp
                .unwrap_or(chrono::Utc::now().timestamp_millis()),
        })
    }
}
