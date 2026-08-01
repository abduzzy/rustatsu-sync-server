use std::sync::Arc;

use crate::application::{
    category::model::CategoryDto,
    error::ApplicationError,
    favourite::model::{FavouriteDto, FavouriteResourceOutput},
    manga::model::MangaDto,
    tag::model::fetch_manga_tags,
};
use crate::domain::{
    category::port::CategoryRepository, favourite::port::FavouriteRepository,
    manga::port::MangaRepository, tag::port::TagRepository, user::port::UserRepository,
};
use tracing::{Level, instrument};

pub struct GetUserFavouriteResourceUseCase {
    pub manga_repository: Arc<dyn MangaRepository>,
    pub tag_repository: Arc<dyn TagRepository>,
    pub category_repository: Arc<dyn CategoryRepository>,
    pub favourite_repository: Arc<dyn FavouriteRepository>,
    pub user_repository: Arc<dyn UserRepository>,
}

impl GetUserFavouriteResourceUseCase {
    #[instrument(name = "usecase::get_user_favourite_resource", skip_all, fields(user_id = %user_id), level = Level::DEBUG, err(level = Level::ERROR))]
    pub async fn execute(&self, user_id: i64) -> Result<FavouriteResourceOutput, ApplicationError> {
        let user = self.user_repository.get_by_id(user_id).await?.ok_or(
            ApplicationError::ResourceNotFound(format!("user {} is missing", user_id)),
        )?;

        let favourites: Vec<FavouriteDto> = self
            .favourite_repository
            .list_by_user_id(user_id)
            .await?
            .into_iter()
            .map(Into::into)
            .collect();
        let categories: Vec<CategoryDto> = self
            .category_repository
            .list_by_user_id(user_id)
            .await?
            .into_iter()
            .map(Into::into)
            .collect();

        if favourites.is_empty() {
            return Ok(FavouriteResourceOutput {
                manga: Vec::new(),
                manga_tags: Vec::new(),
                categories,
                favourites,
                sync_time: user
                    .favourites_sync_timestamp
                    .unwrap_or(chrono::Utc::now().timestamp_millis()),
            });
        }

        let manga_ids: Vec<i64> = favourites.iter().map(|item| item.manga_id).collect();
        let manga: Vec<MangaDto> = self
            .manga_repository
            .list_by_ids(&manga_ids)
            .await?
            .into_iter()
            .map(Into::into)
            .collect();
        let manga_tags = fetch_manga_tags(&self.tag_repository, &manga_ids).await?;

        Ok(FavouriteResourceOutput {
            manga,
            manga_tags,
            categories,
            favourites,
            sync_time: user
                .favourites_sync_timestamp
                .unwrap_or(chrono::Utc::now().timestamp_millis()),
        })
    }
}
