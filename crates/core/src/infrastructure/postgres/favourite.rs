use crate::domain::{
    error::DomainError,
    favourite::{model::Favourite, port::FavouriteRepository},
};
use async_trait::async_trait;
use sqlx::PgPool;
use tracing::{Level, info, instrument};

use crate::infrastructure::postgres::error::map_sqlx_error;

pub struct PostgreSQLFavouriteRepository {
    pub pool: PgPool,
}

#[async_trait]
impl FavouriteRepository for PostgreSQLFavouriteRepository {
    #[instrument(name = "repository::list_user_favourites", skip(self), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn list_by_user_id(&self, user_id: i64) -> Result<Vec<Favourite>, DomainError> {
        let favourites = sqlx::query_as!(
            Favourite,
            r#"
                SELECT manga_id, category_id, user_id, sort_key, created_at, deleted_at, pinned
                FROM favourites
                WHERE user_id = $1;
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        info!("user have {} favourites", favourites.len());

        Ok(favourites)
    }
}
