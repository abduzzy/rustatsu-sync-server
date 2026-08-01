use async_trait::async_trait;

use crate::application::{
    error::ApplicationError,
    favourite::{
        get_user_favourite_resource::GetUserFavouriteResourceUseCase,
        insert_user_favourite_resource::InsertUserFavouriteResourceUseCase,
        model::{FavouriteResourceInput, FavouriteResourceOutput},
    },
};

#[async_trait]
pub trait FavouriteSyncService: Send + Sync {
    async fn get(&self, user_id: i64) -> Result<FavouriteResourceOutput, ApplicationError>;

    async fn insert(
        &self,
        user_id: i64,
        data: FavouriteResourceInput,
    ) -> Result<(), ApplicationError>;
}

/// Composite inbound-port implementation: delegates to the concrete usecases.
pub struct FavouriteSyncServiceImpl {
    pub insert_user_favourite_resource_use_case: InsertUserFavouriteResourceUseCase,
    pub get_user_favourite_resource_use_case: GetUserFavouriteResourceUseCase,
}

#[async_trait]
impl FavouriteSyncService for FavouriteSyncServiceImpl {
    async fn get(&self, user_id: i64) -> Result<FavouriteResourceOutput, ApplicationError> {
        self.get_user_favourite_resource_use_case
            .execute(user_id)
            .await
    }

    async fn insert(
        &self,
        user_id: i64,
        data: FavouriteResourceInput,
    ) -> Result<(), ApplicationError> {
        self.insert_user_favourite_resource_use_case
            .execute(user_id, data)
            .await
    }
}
