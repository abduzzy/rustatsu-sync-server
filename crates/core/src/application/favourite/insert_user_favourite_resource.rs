use std::sync::Arc;

use crate::application::{
    error::ApplicationError, favourite::model::FavouriteResourceInput, sync::collect_sync_assets,
};
use crate::domain::favourite::{model::FavouriteSyncData, port::FavouriteSyncRepository};
use tracing::{Level, instrument};

pub struct InsertUserFavouriteResourceUseCase {
    pub favourite_sync_repository: Arc<dyn FavouriteSyncRepository>,
}

impl InsertUserFavouriteResourceUseCase {
    #[instrument(name = "usecase::insert_user_favourite_resource", skip_all, fields(user_id = %user_id), level = Level::DEBUG, err(level = Level::ERROR))]
    pub async fn execute(
        &self,
        user_id: i64,
        data: FavouriteResourceInput,
    ) -> Result<(), ApplicationError> {
        let (manga, tags, manga_tags) = collect_sync_assets(data.manga, data.tags, data.manga_tags);
        let categories = data
            .categories
            .into_iter()
            .map(|category| category.to_category(user_id))
            .collect();
        let favourites = data
            .favourites
            .into_iter()
            .map(|favourite| favourite.to_favourite(user_id))
            .collect();

        // All writes for this sync run in a single atomic transaction.
        self.favourite_sync_repository
            .sync_all(
                user_id,
                FavouriteSyncData {
                    manga,
                    tags,
                    manga_tags,
                    categories,
                    favourites,
                    sync_time: data.sync_time,
                },
            )
            .await?;

        Ok(())
    }
}
