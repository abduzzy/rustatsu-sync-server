use async_trait::async_trait;
use sqlx::PgPool;
use tracing::{Level, instrument};

use crate::domain::{
    error::DomainError,
    library::{
        model::{
            CategoryContent, Cover, FavouriteCategory, FavouriteCount, FavouriteScope,
            HistoryStats, LibraryFavourite, LibraryFilter, LibraryHistory, LibraryManga,
            MangaReading, NamedCount, ReadingRecord, ReadingStatus, Slice, SyncTimes,
        },
        port::LibraryRepository,
    },
};
use crate::infrastructure::postgres::error::map_sqlx_error;

pub struct PostgreSQLLibraryRepository {
    pub pool: PgPool,
}

#[async_trait]
impl LibraryRepository for PostgreSQLLibraryRepository {
    #[instrument(name = "repository::count_library_history", skip_all, fields(user_id = %user_id), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn count_history(
        &self,
        user_id: i64,
        filter: &LibraryFilter,
        tag: &str,
    ) -> Result<i64, DomainError> {
        sqlx::query_scalar!(
            r#"
                SELECT count(*) AS "count!"
                FROM history
                INNER JOIN mangas ON mangas.id = history.manga_id
                WHERE history.user_id = $1 AND history.deleted_at = 0
                    AND ($2::bool OR (mangas.nsfw OR mangas.content_rating IS NOT DISTINCT FROM 'ADULT') IS NOT TRUE)
                    AND (
                        $3::text = ''
                        OR position(lower($3) IN lower(concat_ws(
                            chr(10), mangas.title, mangas.author, replace(mangas.source, '_', ' ')
                        ))) > 0
                    )
                    AND (
                        $4::text = ''
                        OR EXISTS (
                            SELECT 1
                            FROM manga_tags
                            INNER JOIN tags ON tags.id = manga_tags.tag_id
                            WHERE manga_tags.manga_id = mangas.id AND lower(tags.title) = lower($4)
                        )
                    );
            "#,
            user_id,
            filter.show_nsfw,
            filter.search,
            tag
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx_error)
    }

    #[instrument(name = "repository::list_library_history", skip_all, fields(user_id = %user_id), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn list_history(
        &self,
        user_id: i64,
        filter: &LibraryFilter,
        tag: &str,
        slice: Slice,
    ) -> Result<Vec<LibraryHistory>, DomainError> {
        let rows = sqlx::query!(
            r#"
                SELECT
                    history.updated_at, history.percent, history.chapters,
                    mangas.id, mangas.title, mangas.author, mangas.source, mangas.cover_url,
                    mangas.state,
                    (mangas.nsfw OR mangas.content_rating IS NOT DISTINCT FROM 'ADULT') AS "nsfw!"
                FROM history
                INNER JOIN mangas ON mangas.id = history.manga_id
                WHERE history.user_id = $1 AND history.deleted_at = 0
                    AND ($2::bool OR (mangas.nsfw OR mangas.content_rating IS NOT DISTINCT FROM 'ADULT') IS NOT TRUE)
                    AND (
                        $3::text = ''
                        OR position(lower($3) IN lower(concat_ws(
                            chr(10), mangas.title, mangas.author, replace(mangas.source, '_', ' ')
                        ))) > 0
                    )
                    AND (
                        $6::text = ''
                        OR EXISTS (
                            SELECT 1
                            FROM manga_tags
                            INNER JOIN tags ON tags.id = manga_tags.tag_id
                            WHERE manga_tags.manga_id = mangas.id AND lower(tags.title) = lower($6)
                        )
                    )
                ORDER BY history.updated_at DESC, mangas.id
                LIMIT $4 OFFSET $5;
            "#,
            user_id,
            filter.show_nsfw,
            filter.search,
            slice.limit,
            slice.offset,
            tag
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
                    state: row.state,
                    nsfw: row.nsfw,
                },
                updated_at: row.updated_at,
                percent: row.percent,
                chapters: row.chapters,
            })
            .collect())
    }

    #[instrument(name = "repository::count_library_favourites", skip_all, fields(user_id = %user_id), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn count_favourites(
        &self,
        user_id: i64,
        scope: FavouriteScope,
        filter: &LibraryFilter,
    ) -> Result<FavouriteCount, DomainError> {
        sqlx::query_as!(
            FavouriteCount,
            r#"
                SELECT count(*) AS "rows!", count(DISTINCT mangas.id) AS "manga!"
                FROM favourites
                INNER JOIN mangas ON mangas.id = favourites.manga_id
                INNER JOIN categories
                    ON categories.id = favourites.category_id
                    AND categories.user_id = favourites.user_id
                WHERE favourites.user_id = $1
                    AND favourites.deleted_at = 0
                    AND categories.deleted_at = 0
                    AND ($2::bigint IS NULL OR categories.id = $2)
                    AND ($3::bool OR (mangas.nsfw OR mangas.content_rating IS NOT DISTINCT FROM 'ADULT') IS NOT TRUE)
                    AND (
                        $4::text = ''
                        OR position(lower($4) IN lower(concat_ws(
                            chr(10), mangas.title, mangas.author, replace(mangas.source, '_', ' ')
                        ))) > 0
                    )
                    AND (
                        NOT $5::bool
                        OR NOT EXISTS (
                            SELECT 1
                            FROM history
                            WHERE history.user_id = favourites.user_id
                                AND history.manga_id = favourites.manga_id
                                AND history.deleted_at = 0
                        )
                    );
            "#,
            user_id,
            scope.category_id,
            filter.show_nsfw,
            filter.search,
            scope.unread
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx_error)
    }

    #[instrument(name = "repository::list_library_favourites", skip_all, fields(user_id = %user_id), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn list_favourites(
        &self,
        user_id: i64,
        scope: FavouriteScope,
        filter: &LibraryFilter,
        slice: Slice,
    ) -> Result<Vec<LibraryFavourite>, DomainError> {
        let rows = sqlx::query!(
            r#"
                SELECT
                    favourites.category_id, favourites.pinned,
                    mangas.id, mangas.title, mangas.author, mangas.source, mangas.cover_url,
                    mangas.state,
                    (mangas.nsfw OR mangas.content_rating IS NOT DISTINCT FROM 'ADULT') AS "nsfw!"
                FROM favourites
                INNER JOIN mangas ON mangas.id = favourites.manga_id
                INNER JOIN categories
                    ON categories.id = favourites.category_id
                    AND categories.user_id = favourites.user_id
                WHERE favourites.user_id = $1
                    AND favourites.deleted_at = 0
                    AND categories.deleted_at = 0
                    AND ($2::bigint IS NULL OR categories.id = $2)
                    AND ($3::bool OR (mangas.nsfw OR mangas.content_rating IS NOT DISTINCT FROM 'ADULT') IS NOT TRUE)
                    AND (
                        $4::text = ''
                        OR position(lower($4) IN lower(concat_ws(
                            chr(10), mangas.title, mangas.author, replace(mangas.source, '_', ' ')
                        ))) > 0
                    )
                    AND (
                        NOT $7::bool
                        OR NOT EXISTS (
                            SELECT 1
                            FROM history
                            WHERE history.user_id = favourites.user_id
                                AND history.manga_id = favourites.manga_id
                                AND history.deleted_at = 0
                        )
                    )
                ORDER BY
                    categories.sort_key, categories.id,
                    favourites.sort_key, favourites.created_at DESC, mangas.id
                LIMIT $5 OFFSET $6;
            "#,
            user_id,
            scope.category_id,
            filter.show_nsfw,
            filter.search,
            slice.limit,
            slice.offset,
            scope.unread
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
                    state: row.state,
                    nsfw: row.nsfw,
                },
                category_id: row.category_id,
                pinned: row.pinned,
            })
            .collect())
    }

    #[instrument(name = "repository::list_category_contents", skip_all, fields(user_id = %user_id), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn category_contents(
        &self,
        user_id: i64,
        show_nsfw: bool,
    ) -> Result<Vec<CategoryContent>, DomainError> {
        let rows = sqlx::query!(
            r#"
                SELECT
                    ranked.category_id, ranked.title, ranked.cover_url,
                    ranked.total AS "total!"
                FROM (
                    SELECT
                        favourites.category_id, mangas.title, mangas.cover_url,
                        count(*) OVER (PARTITION BY favourites.category_id) AS total,
                        row_number() OVER (
                            PARTITION BY favourites.category_id
                            ORDER BY favourites.sort_key, favourites.created_at DESC, mangas.id
                        ) AS position
                    FROM favourites
                    INNER JOIN mangas ON mangas.id = favourites.manga_id
                    WHERE favourites.user_id = $1
                        AND favourites.deleted_at = 0
                        AND ($2::bool OR (mangas.nsfw OR mangas.content_rating IS NOT DISTINCT FROM 'ADULT') IS NOT TRUE)
                ) AS ranked
                WHERE ranked.position <= 3
                ORDER BY ranked.category_id, ranked.position;
            "#,
            user_id,
            show_nsfw
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        let mut contents: Vec<CategoryContent> = Vec::new();
        for row in rows {
            let cover = Cover {
                title: row.title,
                cover_url: row.cover_url,
            };
            match contents.last_mut() {
                Some(last) if last.category_id == row.category_id => last.covers.push(cover),
                _ => contents.push(CategoryContent {
                    category_id: row.category_id,
                    count: row.total,
                    covers: vec![cover],
                }),
            }
        }
        Ok(contents)
    }

    #[instrument(name = "repository::library_history_stats", skip_all, fields(user_id = %user_id), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn history_stats(
        &self,
        user_id: i64,
        show_nsfw: bool,
        month_starts: &[i64],
    ) -> Result<HistoryStats, DomainError> {
        // The limits match how the history page rounds to whole percents.
        let status = sqlx::query_as!(
            ReadingStatus,
            r#"
                SELECT
                    count(*) FILTER (WHERE history.percent >= 0.995::real) AS "finished!",
                    count(*) FILTER (
                        WHERE history.percent >= 0.005::real AND history.percent < 0.995::real
                    ) AS "reading!",
                    count(*) FILTER (
                        WHERE history.percent >= 0 AND history.percent < 0.005::real
                    ) AS "opened!",
                    count(*) FILTER (WHERE history.percent < 0) AS "unknown!"
                FROM history
                INNER JOIN mangas ON mangas.id = history.manga_id
                WHERE history.user_id = $1 AND history.deleted_at = 0
                    AND ($2::bool OR (mangas.nsfw OR mangas.content_rating IS NOT DISTINCT FROM 'ADULT') IS NOT TRUE);
            "#,
            user_id,
            show_nsfw
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        let mut months = vec![0; month_starts.len()];
        if !month_starts.is_empty() {
            let counts = sqlx::query!(
                r#"
                    SELECT
                        width_bucket(history.updated_at, $3::bigint[]) AS "month!",
                        count(*) AS "count!"
                    FROM history
                    INNER JOIN mangas ON mangas.id = history.manga_id
                    WHERE history.user_id = $1 AND history.deleted_at = 0
                        AND ($2::bool OR (mangas.nsfw OR mangas.content_rating IS NOT DISTINCT FROM 'ADULT') IS NOT TRUE)
                    GROUP BY 1;
                "#,
                user_id,
                show_nsfw,
                month_starts
            )
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx_error)?;
            for row in counts {
                // Bucket 0 is everything before the first month.
                if let Some(index) = usize::try_from(row.month)
                    .ok()
                    .and_then(|n| n.checked_sub(1))
                {
                    months[index] = row.count;
                }
            }
        }

        let sources = sqlx::query_as!(
            NamedCount,
            r#"
                SELECT mangas.source AS name, count(*) AS "count!"
                FROM history
                INNER JOIN mangas ON mangas.id = history.manga_id
                WHERE history.user_id = $1 AND history.deleted_at = 0
                    AND ($2::bool OR (mangas.nsfw OR mangas.content_rating IS NOT DISTINCT FROM 'ADULT') IS NOT TRUE)
                    AND mangas.source <> ''
                GROUP BY mangas.source
                ORDER BY count(*) DESC, mangas.source;
            "#,
            user_id,
            show_nsfw
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        // Nobody scrolls through thousands of authors.
        let authors = sqlx::query_as!(
            NamedCount,
            r#"
                SELECT btrim(mangas.author) AS "name!", count(*) AS "count!"
                FROM history
                INNER JOIN mangas ON mangas.id = history.manga_id
                WHERE history.user_id = $1 AND history.deleted_at = 0
                    AND ($2::bool OR (mangas.nsfw OR mangas.content_rating IS NOT DISTINCT FROM 'ADULT') IS NOT TRUE)
                    AND btrim(mangas.author) <> ''
                GROUP BY 1
                ORDER BY 2 DESC, 1
                LIMIT 30;
            "#,
            user_id,
            show_nsfw
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        // Sources spell the same tag differently and give it their own ID.
        let tags = sqlx::query_as!(
            NamedCount,
            r#"
                SELECT min(tags.title) AS "name!", count(DISTINCT mangas.id) AS "count!"
                FROM history
                INNER JOIN mangas ON mangas.id = history.manga_id
                INNER JOIN manga_tags ON manga_tags.manga_id = mangas.id
                INNER JOIN tags ON tags.id = manga_tags.tag_id
                WHERE history.user_id = $1 AND history.deleted_at = 0
                    AND ($2::bool OR (mangas.nsfw OR mangas.content_rating IS NOT DISTINCT FROM 'ADULT') IS NOT TRUE)
                    AND btrim(tags.title) <> ''
                GROUP BY lower(tags.title)
                ORDER BY 2 DESC, 1
                LIMIT 30;
            "#,
            user_id,
            show_nsfw
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        Ok(HistoryStats {
            status,
            months,
            sources,
            authors,
            tags,
        })
    }

    #[instrument(name = "repository::library_manga_reading", skip(self), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn manga_reading(
        &self,
        user_id: i64,
        manga_id: i64,
    ) -> Result<MangaReading, DomainError> {
        let history = sqlx::query_as!(
            ReadingRecord,
            r#"
                SELECT created_at, updated_at, percent, chapters
                FROM history
                WHERE user_id = $1 AND manga_id = $2 AND deleted_at = 0;
            "#,
            user_id,
            manga_id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx_error)?;
        let categories = sqlx::query_as!(
            FavouriteCategory,
            r#"
                SELECT categories.id, categories.title
                FROM favourites
                INNER JOIN categories
                    ON categories.id = favourites.category_id
                    AND categories.user_id = favourites.user_id
                WHERE favourites.user_id = $1
                    AND favourites.manga_id = $2
                    AND favourites.deleted_at = 0
                    AND categories.deleted_at = 0
                ORDER BY categories.sort_key, categories.id;
            "#,
            user_id,
            manga_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        Ok(MangaReading {
            history,
            categories,
        })
    }

    #[instrument(name = "repository::library_sync_times", skip(self), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn sync_times(&self, user_id: i64) -> Result<SyncTimes, DomainError> {
        sqlx::query_as!(
            SyncTimes,
            r#"
                SELECT
                    history_sync_timestamp AS history,
                    favourites_sync_timestamp AS favourites
                FROM users
                WHERE id = $1;
            "#,
            user_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx_error)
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
