use async_trait::async_trait;

use crate::application::{
    error::ApplicationError,
    library::model::{FavouritesOutput, LibraryHistory},
};

/// The web app's view of a reader's library: live rows only.
#[async_trait]
pub trait LibraryService: Send + Sync {
    /// Newest first.
    async fn history(&self, user_id: i64) -> Result<Vec<LibraryHistory>, ApplicationError>;
    async fn favourites(&self, user_id: i64) -> Result<FavouritesOutput, ApplicationError>;
    async fn remove_history(&self, user_id: i64, manga_id: i64) -> Result<(), ApplicationError>;
    async fn remove_favourite(
        &self,
        user_id: i64,
        category_id: i64,
        manga_id: i64,
    ) -> Result<(), ApplicationError>;
}
