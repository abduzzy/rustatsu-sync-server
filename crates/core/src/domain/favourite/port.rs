use async_trait::async_trait;

use crate::domain::{
    error::DomainError,
    favourite::model::{Favourite, FavouriteSyncData},
};

/// Read-side favourite repository.
#[async_trait]
pub trait FavouriteRepository: Send + Sync {
    async fn list_by_user_id(&self, user_id: i64) -> Result<Vec<Favourite>, DomainError>;
}

/// Atomic-sync port: all writes for one favourites sync run inside a single
/// transaction.
#[async_trait]
pub trait FavouriteSyncRepository: Send + Sync {
    async fn sync_all(&self, user_id: i64, data: FavouriteSyncData) -> Result<(), DomainError>;
}
