use async_trait::async_trait;

use crate::application::{
    error::ApplicationError,
    library::model::{
        CategoryOverview, FavouritesPage, LibraryFilter, LibraryHistory, LibraryStats, Page,
    },
};

/// The web app's view of a reader's library: live rows only.
#[async_trait]
pub trait LibraryService: Send + Sync {
    /// Newest first. Pages count from 1.
    async fn history(
        &self,
        user_id: i64,
        filter: LibraryFilter,
        page: i64,
    ) -> Result<Page<LibraryHistory>, ApplicationError>;
    /// All categories one after another, or a single one.
    async fn favourites(
        &self,
        user_id: i64,
        category_id: Option<i64>,
        filter: LibraryFilter,
        page: i64,
    ) -> Result<FavouritesPage, ApplicationError>;
    /// In the reader's order, including empty ones, but without those that hold
    /// only hidden manga.
    async fn categories(
        &self,
        user_id: i64,
        show_nsfw: bool,
    ) -> Result<Vec<CategoryOverview>, ApplicationError>;
    /// `month_starts` are Unix epoch milliseconds, because only the browser
    /// knows the reader's time zone.
    async fn stats(
        &self,
        user_id: i64,
        show_nsfw: bool,
        month_starts: Vec<i64>,
    ) -> Result<LibraryStats, ApplicationError>;
    async fn remove_history(&self, user_id: i64, manga_id: i64) -> Result<(), ApplicationError>;
    async fn remove_favourite(
        &self,
        user_id: i64,
        category_id: i64,
        manga_id: i64,
    ) -> Result<(), ApplicationError>;
}
