use async_trait::async_trait;
use sqlx::PgPool;
use tracing::{Level, instrument};

use crate::domain::{
    error::DomainError,
    library::{
        model::{LibraryFavourite, LibraryHistory, LibraryManga},
        port::LibraryRepository,
    },
};
use crate::infrastructure::postgres::error::map_sqlx_error;

pub struct PostgreSQLLibraryRepository {
    pub pool: PgPool,
}

#[async_trait]
impl LibraryRepository for PostgreSQLLibraryRepository {
    #[instrument(name = "repository::list_library_history", skip(self), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn list_history(&self, user_id: i64) -> Result<Vec<LibraryHistory>, DomainError> {
        let rows = sqlx::query!(
            r#"
                SELECT
                    history.updated_at, history.percent,
                    mangas.id, mangas.title, mangas.author, mangas.source, mangas.cover_url,
                    (mangas.nsfw OR mangas.content_rating IS NOT DISTINCT FROM 'ADULT') AS "nsfw!"
                FROM history
                INNER JOIN mangas ON mangas.id = history.manga_id
                WHERE history.user_id = $1 AND history.deleted_at = 0
                ORDER BY history.updated_at DESC, mangas.id;
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        Ok(rows
            .into_iter()
            .map(|row| LibraryHistory {
                manga: LibraryManga {
                    id: row.id,
                    title: row.title,
                    author: row.author,
                    source: row.source,
                    cover_url: row.cover_url,
                    nsfw: row.nsfw,
                },
                updated_at: row.updated_at,
                percent: row.percent,
            })
            .collect())
    }

    #[instrument(name = "repository::list_library_favourites", skip(self), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn list_favourites(&self, user_id: i64) -> Result<Vec<LibraryFavourite>, DomainError> {
        let rows = sqlx::query!(
            r#"
                SELECT
                    favourites.category_id, favourites.pinned,
                    mangas.id, mangas.title, mangas.author, mangas.source, mangas.cover_url,
                    (mangas.nsfw OR mangas.content_rating IS NOT DISTINCT FROM 'ADULT') AS "nsfw!"
                FROM favourites
                INNER JOIN mangas ON mangas.id = favourites.manga_id
                INNER JOIN categories
                    ON categories.id = favourites.category_id
                    AND categories.user_id = favourites.user_id
                WHERE favourites.user_id = $1
                    AND favourites.deleted_at = 0
                    AND categories.deleted_at = 0
                ORDER BY favourites.sort_key, favourites.created_at DESC, mangas.id;
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        Ok(rows
            .into_iter()
            .map(|row| LibraryFavourite {
                manga: LibraryManga {
                    id: row.id,
                    title: row.title,
                    author: row.author,
                    source: row.source,
                    cover_url: row.cover_url,
                    nsfw: row.nsfw,
                },
                category_id: row.category_id,
                pinned: row.pinned,
            })
            .collect())
    }

    #[instrument(name = "repository::remove_history", skip(self), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn remove_history(
        &self,
        user_id: i64,
        manga_id: i64,
        now: i64,
    ) -> Result<bool, DomainError> {
        let result = sqlx::query!(
            r#"
                UPDATE history
                SET deleted_at = $3, web_changed_at = $3
                WHERE user_id = $1 AND manga_id = $2 AND deleted_at = 0;
            "#,
            user_id,
            manga_id,
            now
        )
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        Ok(result.rows_affected() > 0)
    }

    #[instrument(name = "repository::remove_favourite", skip(self), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn remove_favourite(
        &self,
        user_id: i64,
        category_id: i64,
        manga_id: i64,
        now: i64,
    ) -> Result<bool, DomainError> {
        let result = sqlx::query!(
            r#"
                UPDATE favourites
                SET deleted_at = $4, web_changed_at = $4
                WHERE user_id = $1 AND category_id = $2 AND manga_id = $3 AND deleted_at = 0;
            "#,
            user_id,
            category_id,
            manga_id,
            now
        )
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        Ok(result.rows_affected() > 0)
    }
}
