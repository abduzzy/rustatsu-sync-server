use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;

use crate::application::{
    category::model::CategoryDto,
    error::ApplicationError,
    library::{
        model::{FavouritesOutput, LibraryHistory},
        port::LibraryService,
    },
};
use crate::domain::{category::port::CategoryRepository, library::port::LibraryRepository};

pub struct LibraryServiceImpl {
    pub library_repository: Arc<dyn LibraryRepository>,
    pub category_repository: Arc<dyn CategoryRepository>,
}

fn found(removed: bool) -> Result<(), ApplicationError> {
    if removed {
        Ok(())
    } else {
        Err(ApplicationError::ResourceNotFound(
            "This item was already removed".to_string(),
        ))
    }
}

#[async_trait]
impl LibraryService for LibraryServiceImpl {
    async fn history(&self, user_id: i64) -> Result<Vec<LibraryHistory>, ApplicationError> {
        Ok(self.library_repository.list_history(user_id).await?)
    }

    async fn favourites(&self, user_id: i64) -> Result<FavouritesOutput, ApplicationError> {
        let favourites = self.library_repository.list_favourites(user_id).await?;
        let mut categories: Vec<CategoryDto> = self
            .category_repository
            .list_by_user_id(user_id)
            .await?
            .into_iter()
            .filter(|category| category.deleted_at == 0)
            .map(Into::into)
            .collect();
        categories.sort_by_key(|category| (category.sort_key, category.id));

        Ok(FavouritesOutput {
            categories,
            favourites,
        })
    }

    async fn remove_history(&self, user_id: i64, manga_id: i64) -> Result<(), ApplicationError> {
        let now = Utc::now().timestamp_millis();
        found(
            self.library_repository
                .remove_history(user_id, manga_id, now)
                .await?,
        )
    }

    async fn remove_favourite(
        &self,
        user_id: i64,
        category_id: i64,
        manga_id: i64,
    ) -> Result<(), ApplicationError> {
        let now = Utc::now().timestamp_millis();
        found(
            self.library_repository
                .remove_favourite(user_id, category_id, manga_id, now)
                .await?,
        )
    }
}
