use async_trait::async_trait;

use crate::domain::{
    error::DomainError,
    library::model::{
        CategoryContent, FavouriteCount, FavouriteScope, HistoryStats, LibraryFavourite,
        LibraryFilter, LibraryHistory, MangaReading, Slice, SyncTimes,
    },
};

/// What the web app reads and removes. Lists hold live rows only.
#[async_trait]
pub trait LibraryRepository: Send + Sync {
    /// An empty `tag` is any.
    async fn count_history(
        &self,
        user_id: i64,
        filter: &LibraryFilter,
        tag: &str,
    ) -> Result<i64, DomainError>;
    async fn list_history(
        &self,
        user_id: i64,
        filter: &LibraryFilter,
        tag: &str,
        slice: Slice,
    ) -> Result<Vec<LibraryHistory>, DomainError>;
    async fn count_favourites(
        &self,
        user_id: i64,
        scope: FavouriteScope,
        filter: &LibraryFilter,
    ) -> Result<FavouriteCount, DomainError>;
    /// Category by category, in display order.
    async fn list_favourites(
        &self,
        user_id: i64,
        scope: FavouriteScope,
        filter: &LibraryFilter,
        slice: Slice,
    ) -> Result<Vec<LibraryFavourite>, DomainError>;
    /// Leaves out empty categories.
    async fn category_contents(
        &self,
        user_id: i64,
        show_nsfw: bool,
    ) -> Result<Vec<CategoryContent>, DomainError>;
    /// `month_starts` are Unix epoch milliseconds in ascending order.
    async fn history_stats(
        &self,
        user_id: i64,
        show_nsfw: bool,
        month_starts: &[i64],
    ) -> Result<HistoryStats, DomainError>;
    async fn manga_reading(&self, user_id: i64, manga_id: i64)
    -> Result<MangaReading, DomainError>;
    async fn sync_times(&self, user_id: i64) -> Result<SyncTimes, DomainError>;
    /// Returns `false` when there was nothing to remove.
    async fn remove_history(
        &self,
        user_id: i64,
        manga_id: i64,
        now: i64,
    ) -> Result<bool, DomainError>;
    /// Returns `false` when there was nothing to remove.
    async fn remove_favourite(
        &self,
        user_id: i64,
        category_id: i64,
        manga_id: i64,
        now: i64,
    ) -> Result<bool, DomainError>;
}
