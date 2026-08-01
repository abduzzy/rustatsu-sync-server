use crate::domain::{
    category::model::Category,
    error::DomainError,
    favourite::{
        model::{Favourite, FavouriteSyncData},
        port::FavouriteSyncRepository,
    },
    history::{
        model::{History, HistorySyncData},
        port::HistorySyncRepository,
    },
    manga::model::Manga,
    manga_tag::model::MangaTagLink,
    tag::model::Tag,
};
use async_trait::async_trait;
use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder};
use tracing::{Level, info, instrument};

use crate::infrastructure::postgres::error::map_sqlx_error;

const MAX_DEADLOCK_RETRIES: u32 = 4;
const DEADLOCK_BACKOFF_BASE_MS: u64 = 50;

fn is_sqlx_deadlock(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|db_err| db_err.code())
        .map(|code| code == "40P01" || code == "40001")
        .unwrap_or(false)
}

async fn sync_favourite_transaction(
    pool: &PgPool,
    user_id: i64,
    data: &FavouriteSyncData,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    if !data.manga.is_empty() {
        insert_manga(&mut tx, &data.manga).await?;
    }

    if !data.tags.is_empty() {
        insert_tags(&mut tx, &data.tags).await?;
    }

    if !data.manga_tags.is_empty() {
        insert_manga_tags(&mut tx, &data.manga_tags).await?;
    }

    if !data.categories.is_empty() {
        insert_categories(&mut tx, &data.categories).await?;
    }

    if !data.favourites.is_empty() {
        insert_favourites(&mut tx, &data.favourites).await?;

        sqlx::query!(
            r#"
                UPDATE users
                SET
                    favourites_sync_timestamp = $1
                WHERE
                    id = $2;
            "#,
            data.sync_time,
            user_id
        )
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(())
}

async fn sync_history_transaction(
    pool: &PgPool,
    user_id: i64,
    data: &HistorySyncData,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    if !data.manga.is_empty() {
        insert_manga(&mut tx, &data.manga).await?;
    }

    if !data.tags.is_empty() {
        insert_tags(&mut tx, &data.tags).await?;
    }

    if !data.manga_tags.is_empty() {
        insert_manga_tags(&mut tx, &data.manga_tags).await?;
    }

    if !data.history.is_empty() {
        insert_history(&mut tx, &data.history).await?;

        sqlx::query!(
            r#"
                UPDATE users
                SET
                    history_sync_timestamp = $1
                WHERE
                    id = $2;
            "#,
            data.sync_time,
            user_id
        )
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(())
}

/// Atomic-sync adapter for favourites: one transaction across
/// mangas → tags → manga_tags → categories → favourites → users.
pub struct PostgreSQLFavouriteSyncRepository {
    pub pool: PgPool,
}

#[async_trait]
impl FavouriteSyncRepository for PostgreSQLFavouriteSyncRepository {
    #[instrument(name = "repository::sync_favourite_resource", skip_all, fields(user_id = %user_id), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn sync_all(&self, user_id: i64, data: FavouriteSyncData) -> Result<(), DomainError> {
        info!("syncing {} favourites", data.favourites.len());

        let mut attempts = 0;
        loop {
            match sync_favourite_transaction(&self.pool, user_id, &data).await {
                Ok(()) => return Ok(()),
                Err(error) if is_sqlx_deadlock(&error) => {
                    attempts += 1;
                    if attempts >= MAX_DEADLOCK_RETRIES {
                        return Err(map_sqlx_error(error));
                    }
                    let backoff_ms = DEADLOCK_BACKOFF_BASE_MS * 2_u64.pow(attempts - 1);
                    tokio::time::sleep(std::time::Duration::from_millis(backoff_ms)).await;
                }
                Err(error) => return Err(map_sqlx_error(error)),
            }
        }
    }
}

/// Atomic-sync adapter for history: one transaction across
/// mangas → tags → manga_tags → history → users.
pub struct PostgreSQLHistorySyncRepository {
    pub pool: PgPool,
}

#[async_trait]
impl HistorySyncRepository for PostgreSQLHistorySyncRepository {
    #[instrument(name = "repository::sync_history_resource", skip_all, fields(user_id = %user_id), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn sync_all(&self, user_id: i64, data: HistorySyncData) -> Result<(), DomainError> {
        info!("syncing {} history", data.history.len());

        let mut attempts = 0;
        loop {
            match sync_history_transaction(&self.pool, user_id, &data).await {
                Ok(()) => return Ok(()),
                Err(error) if is_sqlx_deadlock(&error) => {
                    attempts += 1;
                    if attempts >= MAX_DEADLOCK_RETRIES {
                        return Err(map_sqlx_error(error));
                    }
                    let backoff_ms = DEADLOCK_BACKOFF_BASE_MS * 2_u64.pow(attempts - 1);
                    tokio::time::sleep(std::time::Duration::from_millis(backoff_ms)).await;
                }
                Err(error) => return Err(map_sqlx_error(error)),
            }
        }
    }
}

async fn insert_manga(conn: &mut PgConnection, manga: &[Manga]) -> Result<(), sqlx::Error> {
    for chunk in manga.chunks(300) {
        let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
            r#"INSERT INTO mangas (id, title, alt_title, url, public_url, rating, nsfw, content_rating, cover_url, large_cover_url, state, author, source)"#,
        );

        builder.push_values(chunk, |mut b, m| {
            b.push_bind(m.id)
                .push_bind(&m.title)
                .push_bind(&m.alt_title)
                .push_bind(&m.url)
                .push_bind(&m.public_url)
                .push_bind(m.rating)
                .push_bind(m.nsfw)
                .push_bind(&m.content_rating)
                .push_bind(&m.cover_url)
                .push_bind(&m.large_cover_url)
                .push_bind(&m.state)
                .push_bind(&m.author)
                .push_bind(&m.source);
        });

        builder.push(
            r#" ON CONFLICT (id)
                DO UPDATE SET
                    title = EXCLUDED.title, 
                    alt_title = EXCLUDED.alt_title, 
                    url = EXCLUDED.url, 
                    public_url = EXCLUDED.public_url, 
                    rating = EXCLUDED.rating, 
                    nsfw = EXCLUDED.nsfw,
                    content_rating = EXCLUDED.content_rating, 
                    cover_url = EXCLUDED.cover_url, 
                    large_cover_url = EXCLUDED.large_cover_url, 
                    state = EXCLUDED.state, 
                    author = EXCLUDED.author, 
                    source = EXCLUDED.source;
            "#,
        );

        builder.build().execute(&mut *conn).await?;
    }

    Ok(())
}

async fn insert_tags(conn: &mut PgConnection, tags: &[Tag]) -> Result<(), sqlx::Error> {
    for chunk in tags.chunks(300) {
        let mut builder: QueryBuilder<Postgres> =
            QueryBuilder::new(r#"INSERT INTO tags (id, title, key, source, pinned)"#);

        builder.push_values(chunk, |mut b, tag| {
            b.push_bind(tag.id)
                .push_bind(&tag.title)
                .push_bind(&tag.key)
                .push_bind(&tag.source)
                .push_bind(tag.pinned);
        });

        builder.push(
            r#" ON CONFLICT (id)
                DO UPDATE SET
                    title = EXCLUDED.title,
                    key = EXCLUDED.key,
                    source = EXCLUDED.source,
                    pinned = EXCLUDED.pinned;
            "#,
        );

        builder.build().execute(&mut *conn).await?;
    }

    Ok(())
}

async fn insert_manga_tags(
    conn: &mut PgConnection,
    manga_tags: &[MangaTagLink],
) -> Result<(), sqlx::Error> {
    // Keep chunk sizes consistent with the other insert helpers.
    for chunk in manga_tags.chunks(300) {
        let mut builder: QueryBuilder<Postgres> =
            QueryBuilder::new(r#"INSERT INTO manga_tags (manga_id, tag_id)"#);

        builder.push_values(chunk, |mut b, manga_tag| {
            b.push_bind(manga_tag.manga_id).push_bind(manga_tag.tag_id);
        });

        builder.push(
            r#" 
                ON CONFLICT (manga_id, tag_id)
                DO NOTHING;
            "#,
        );

        builder.build().execute(&mut *conn).await?;
    }

    Ok(())
}

async fn insert_categories(
    conn: &mut PgConnection,
    categories: &[Category],
) -> Result<(), sqlx::Error> {
    for chunk in categories.chunks(300) {
        let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
            r#"INSERT INTO categories (id, created_at, sort_key, title, "order", user_id, track, show_in_lib, deleted_at)"#,
        );

        builder.push_values(chunk, |mut b, category| {
            b.push_bind(category.id)
                .push_bind(category.created_at)
                .push_bind(category.sort_key)
                .push_bind(&category.title)
                .push_bind(&category.order)
                .push_bind(category.user_id)
                .push_bind(category.track)
                .push_bind(category.show_in_lib)
                .push_bind(category.deleted_at);
        });

        builder.push(
            r#" 
            ON CONFLICT (id, user_id)
            DO UPDATE SET 
                created_at = EXCLUDED.created_at,
                sort_key = EXCLUDED.sort_key,
                title = EXCLUDED.title,
                "order" = EXCLUDED.order,
                track = EXCLUDED.track,
                show_in_lib = EXCLUDED.show_in_lib,
                deleted_at = EXCLUDED.deleted_at;
        "#,
        );

        builder.build().execute(&mut *conn).await?;
    }

    Ok(())
}

async fn insert_favourites(
    conn: &mut PgConnection,
    favourites: &[Favourite],
) -> Result<(), sqlx::Error> {
    for chunk in favourites.chunks(300) {
        let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
            r#"INSERT INTO favourites (manga_id, category_id, user_id, sort_key, created_at, deleted_at, pinned)"#,
        );

        builder.push_values(chunk, |mut b, favourite| {
            b.push_bind(favourite.manga_id)
                .push_bind(favourite.category_id)
                .push_bind(favourite.user_id)
                .push_bind(favourite.sort_key)
                .push_bind(favourite.created_at)
                .push_bind(favourite.deleted_at)
                .push_bind(favourite.pinned);
        });

        builder.push(
            r#" 
            ON CONFLICT (manga_id, user_id, category_id)
            DO UPDATE SET 
                created_at = EXCLUDED.created_at,
                sort_key = EXCLUDED.sort_key,
                deleted_at = EXCLUDED.deleted_at,
                pinned = EXCLUDED.pinned;
        "#,
        );

        builder.build().execute(&mut *conn).await?;
    }

    Ok(())
}

async fn insert_history(conn: &mut PgConnection, history: &[History]) -> Result<(), sqlx::Error> {
    for chunk in history.chunks(300) {
        let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
            r#"
                INSERT INTO history 
                    (manga_id, created_at, updated_at, chapter_id, page, scroll, percent, chapters, deleted_at, user_id)"#,
        );

        builder.push_values(chunk, |mut b, history_item| {
            b.push_bind(history_item.manga_id)
                .push_bind(history_item.created_at)
                .push_bind(history_item.updated_at)
                .push_bind(history_item.chapter_id)
                .push_bind(history_item.page)
                .push_bind(history_item.scroll)
                .push_bind(history_item.percent)
                .push_bind(history_item.chapters)
                .push_bind(history_item.deleted_at)
                .push_bind(history_item.user_id);
        });

        builder.push(
            r#" 
                ON CONFLICT (manga_id, user_id)
                DO UPDATE SET 
                    created_at = EXCLUDED.created_at,
                    updated_at = EXCLUDED.updated_at,
                    chapter_id = EXCLUDED.chapter_id,
                    page = EXCLUDED.page,
                    scroll = EXCLUDED.scroll,
                    percent = EXCLUDED.percent,
                    chapters = EXCLUDED.chapters,
                    deleted_at = EXCLUDED.deleted_at
                -- Never let a stale client clobber newer rows (mirrors the
                -- legacy `existed.updatedAt > history.updatedAt -> skip` guard).
                WHERE history.updated_at <= EXCLUDED.updated_at;
            "#,
        );

        builder.build().execute(&mut *conn).await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use sqlx::{Executor, PgPool, postgres::PgPoolOptions};
    use uuid::Uuid;

    use super::{PostgreSQLFavouriteSyncRepository, PostgreSQLHistorySyncRepository};
    use crate::domain::{
        category::model::Category,
        favourite::{
            model::{Favourite, FavouriteSyncData},
            port::FavouriteSyncRepository,
        },
        history::{
            model::{History, HistorySyncData},
            port::HistorySyncRepository,
        },
        manga::model::Manga,
        manga_tag::model::MangaTagLink,
        tag::model::Tag,
    };

    const USER_ID: i64 = 1;

    struct TestDb {
        name: String,
        pool: PgPool,
    }

    async fn setup() -> Option<TestDb> {
        let database_url = std::env::var("DATABASE_URL").ok()?;

        let admin_pool = PgPoolOptions::new()
            .max_connections(1)
            .connect(&database_url)
            .await
            .ok()?;

        let name = format!("rustatsu_test_{}", Uuid::new_v4().simple());
        admin_pool
            .execute(format!("CREATE DATABASE {};", name).as_str())
            .await
            .ok()?;
        drop(admin_pool);

        let pool = PgPoolOptions::new()
            .max_connections(2)
            .connect(format!("{}/{}", database_url, name).as_str())
            .await
            .ok()?;

        sqlx::migrate!("../../migrations").run(&pool).await.ok()?;

        sqlx::query("INSERT INTO users (id, email, password, nickname, favourites_sync_timestamp, history_sync_timestamp) VALUES ($1, 'test@email.com', 'password', 'test', NULL, NULL)")
            .bind(USER_ID)
            .execute(&pool)
            .await
            .ok()?;

        Some(TestDb { name, pool })
    }

    async fn cleanup(test_db: TestDb) {
        test_db.pool.close().await;

        let database_url = std::env::var("DATABASE_URL").ok();
        if let Some(database_url) = database_url {
            let admin_pool = PgPoolOptions::new()
                .max_connections(1)
                .connect(&database_url)
                .await;
            if let Ok(admin_pool) = admin_pool {
                let _ = admin_pool
                    .execute(
                        format!("DROP DATABASE IF EXISTS {} WITH (FORCE);", test_db.name).as_str(),
                    )
                    .await;
            }
        }
    }

    fn manga(id: i64) -> Manga {
        Manga {
            id,
            title: format!("manga-{id}"),
            alt_title: None,
            url: format!("url-{id}"),
            public_url: format!("public-url-{id}"),
            rating: 8.0,
            content_rating: None,
            nsfw: false,
            cover_url: format!("cover-{id}"),
            large_cover_url: None,
            state: None,
            author: None,
            source: "source".to_string(),
        }
    }

    #[tokio::test]
    async fn favourite_sync_should_be_atomic_when_it_fails_midway() {
        let Some(test_db) = setup().await else {
            return;
        };

        let repository = PostgreSQLFavouriteSyncRepository {
            pool: test_db.pool.clone(),
        };

        let data = FavouriteSyncData {
            manga: vec![manga(1)],
            tags: vec![Tag {
                id: 1,
                title: "tag".to_string(),
                key: "key".to_string(),
                source: "source".to_string(),
                pinned: false,
            }],
            manga_tags: vec![MangaTagLink {
                manga_id: 1,
                tag_id: 1,
            }],
            categories: vec![Category {
                id: 1,
                created_at: 0,
                sort_key: 0,
                title: "category".to_string(),
                order: "1".to_string(),
                user_id: USER_ID,
                track: false,
                show_in_lib: true,
                deleted_at: 0,
            }],
            favourites: vec![Favourite {
                manga_id: 1,
                category_id: 999,
                user_id: USER_ID,
                sort_key: 0,
                created_at: 0,
                deleted_at: 0,
                pinned: false,
            }],
            sync_time: 1234,
        };

        let result = repository.sync_all(USER_ID, data).await;
        assert!(result.is_err());

        let manga_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM mangas;")
            .fetch_one(&test_db.pool)
            .await
            .unwrap();
        assert_eq!(
            manga_count, 0,
            "no partial manga rows may survive a failed sync"
        );

        let timestamp: Option<i64> =
            sqlx::query_scalar("SELECT favourites_sync_timestamp FROM users WHERE id = $1;")
                .bind(USER_ID)
                .fetch_one(&test_db.pool)
                .await
                .unwrap();
        assert_eq!(
            timestamp, None,
            "sync timestamp must not be updated on failure"
        );

        cleanup(test_db).await;
    }

    #[tokio::test]
    async fn history_sync_should_be_atomic_when_it_fails_midway() {
        let Some(test_db) = setup().await else {
            return;
        };

        let repository = PostgreSQLHistorySyncRepository {
            pool: test_db.pool.clone(),
        };

        let data = HistorySyncData {
            manga: vec![manga(1)],
            tags: vec![],
            manga_tags: vec![],
            history: vec![History {
                manga_id: 1,
                created_at: 0,
                updated_at: 0,
                chapter_id: 1,
                page: 1,
                scroll: 0.0,
                percent: 50.0,
                chapters: 1,
                deleted_at: 0,
                user_id: 999,
            }],
            sync_time: 1234,
        };

        let result = repository.sync_all(USER_ID, data).await;
        assert!(result.is_err());

        let manga_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM mangas;")
            .fetch_one(&test_db.pool)
            .await
            .unwrap();
        assert_eq!(
            manga_count, 0,
            "no partial manga rows may survive a failed sync"
        );

        let timestamp: Option<i64> =
            sqlx::query_scalar("SELECT history_sync_timestamp FROM users WHERE id = $1;")
                .bind(USER_ID)
                .fetch_one(&test_db.pool)
                .await
                .unwrap();
        assert_eq!(
            timestamp, None,
            "sync timestamp must not be updated on failure"
        );

        cleanup(test_db).await;
    }
}
