use crate::domain::{
    error::DomainError,
    history::{model::History, port::HistoryRepository},
};
use async_trait::async_trait;
use sqlx::PgPool;
use tracing::{Level, info, instrument};

use crate::infrastructure::postgres::error::map_sqlx_error;

pub struct PostgreSQLHistoryRepository {
    pub pool: PgPool,
}

#[async_trait]
impl HistoryRepository for PostgreSQLHistoryRepository {
    #[instrument(name = "repository::list_user_history", skip(self), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn list_by_user_id(&self, user_id: i64) -> Result<Vec<History>, DomainError> {
        let history = sqlx::query_as!(
            History,
            r#"
                SELECT 
                    manga_id, created_at, updated_at,
                    chapter_id, page, scroll,
                    percent, chapters, deleted_at,
                    user_id
                FROM
                    history
                WHERE user_id = $1;
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        info!("user have {} history", history.len());

        Ok(history)
    }
}
