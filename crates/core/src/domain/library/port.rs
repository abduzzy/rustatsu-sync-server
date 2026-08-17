use async_trait::async_trait;

use crate::domain::{
    error::DomainError,
    library::model::{LibraryFavourite, LibraryHistory},
};

/// What the web app reads and removes. Lists hold live rows only.
#[async_trait]
pub trait LibraryRepository: Send + Sync {
    async fn list_history(&self, user_id: i64) -> Result<Vec<LibraryHistory>, DomainError>;
    async fn list_favourites(&self, user_id: i64) -> Result<Vec<LibraryFavourite>, DomainError>;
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
