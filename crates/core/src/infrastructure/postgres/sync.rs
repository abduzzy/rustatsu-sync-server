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

pub(super) const MAX_DEADLOCK_RETRIES: u32 = 4;
pub(super) const DEADLOCK_BACKOFF_BASE_MS: u64 = 50;

pub(super) fn is_sqlx_deadlock(error: &sqlx::Error) -> bool {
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
                deleted_at = EXCLUDED.deleted_at
                -- A phone may flip the deleted state only with a change newer than
                -- the last one made on the web (docs/adr/0004).
                WHERE (
                    categories.web_changed_at = 0
                    OR (categories.deleted_at = 0) = (EXCLUDED.deleted_at = 0)
                    OR GREATEST(EXCLUDED.created_at, EXCLUDED.deleted_at) > categories.web_changed_at
                );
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
                pinned = EXCLUDED.pinned
                -- A phone may flip the deleted state only with a change newer than
                -- the last one made on the web (docs/adr/0004).
                WHERE (
                    favourites.web_changed_at = 0
                    OR (favourites.deleted_at = 0) = (EXCLUDED.deleted_at = 0)
                    OR GREATEST(EXCLUDED.created_at, EXCLUDED.deleted_at) > favourites.web_changed_at
                );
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
                WHERE history.updated_at <= EXCLUDED.updated_at
                -- A phone may flip the deleted state only with a change newer than
                -- the last one made on the web (docs/adr/0004).
                AND (
                    history.web_changed_at = 0
                    OR (history.deleted_at = 0) = (EXCLUDED.deleted_at = 0)
                    OR GREATEST(EXCLUDED.created_at, EXCLUDED.updated_at, EXCLUDED.deleted_at) > history.web_changed_at
                );
            "#,
        );

        builder.build().execute(&mut *conn).await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use sqlx::{
        Executor, PgPool,
        postgres::{PgConnectOptions, PgPoolOptions},
    };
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
        options: PgConnectOptions,
    }

    async fn admin_pool(options: PgConnectOptions) -> PgPool {
        PgPoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .expect("failed to connect with DATABASE_URL")
    }

    /// Returns `None` only when `DATABASE_URL` isn't set outside CI. Any other
    /// problem fails the test instead of skipping it.
    async fn setup() -> Option<TestDb> {
        let Ok(database_url) = std::env::var("DATABASE_URL") else {
            assert!(
                std::env::var("CI").is_err(),
                "DATABASE_URL must be set in CI"
            );
            eprintln!("skipped: DATABASE_URL is not set");
            return None;
        };
        let options: PgConnectOptions = database_url.parse().expect("invalid DATABASE_URL");

        let name = format!("rustatsu_test_{}", Uuid::new_v4().simple());
        admin_pool(options.clone())
            .await
            .execute(sqlx::AssertSqlSafe(format!("CREATE DATABASE {name};")))
            .await
            .expect("failed to create the test database");

        let pool = PgPoolOptions::new()
            .max_connections(2)
            .connect_with(options.clone().database(&name))
            .await
            .expect("failed to connect to the test database");

        sqlx::migrate!("../../migrations")
            .run(&pool)
            .await
            .expect("failed to run migrations");

        sqlx::query("INSERT INTO users (id, email, password, nickname, favourites_sync_timestamp, history_sync_timestamp) VALUES ($1, 'test@email.com', 'password', 'test', NULL, NULL)")
            .bind(USER_ID)
            .execute(&pool)
            .await
            .expect("failed to create the test user");

        Some(TestDb {
            name,
            pool,
            options,
        })
    }

    async fn cleanup(test_db: TestDb) {
        test_db.pool.close().await;

        admin_pool(test_db.options)
            .await
            .execute(sqlx::AssertSqlSafe(format!(
                "DROP DATABASE IF EXISTS {} WITH (FORCE);",
                test_db.name
            )))
            .await
            .expect("failed to drop the test database");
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

    const WEB: i64 = 5_000;

    fn category(created_at: i64, deleted_at: i64) -> Category {
        Category {
            id: 1,
            created_at,
            sort_key: 0,
            title: "category".to_string(),
            order: "NEWEST".to_string(),
            user_id: USER_ID,
            track: false,
            show_in_lib: true,
            deleted_at,
        }
    }

    fn favourite(created_at: i64, deleted_at: i64, sort_key: i32) -> Favourite {
        Favourite {
            manga_id: 1,
            category_id: 1,
            user_id: USER_ID,
            sort_key,
            created_at,
            deleted_at,
            pinned: false,
        }
    }

    async fn sync_favourites(pool: &PgPool, category: Category, favourite: Favourite) {
        PostgreSQLFavouriteSyncRepository { pool: pool.clone() }
            .sync_all(
                USER_ID,
                FavouriteSyncData {
                    manga: vec![manga(1)],
                    tags: vec![],
                    manga_tags: vec![],
                    categories: vec![category],
                    favourites: vec![favourite],
                    sync_time: 1,
                },
            )
            .await
            .unwrap();
    }

    async fn sync_history(pool: &PgPool, created_at: i64, updated_at: i64, deleted_at: i64) {
        PostgreSQLHistorySyncRepository { pool: pool.clone() }
            .sync_all(
                USER_ID,
                HistorySyncData {
                    manga: vec![manga(1)],
                    tags: vec![],
                    manga_tags: vec![],
                    history: vec![History {
                        manga_id: 1,
                        created_at,
                        updated_at,
                        chapter_id: 1,
                        page: 1,
                        scroll: 0.0,
                        percent: 0.5,
                        chapters: 1,
                        deleted_at,
                        user_id: USER_ID,
                    }],
                    sync_time: 1,
                },
            )
            .await
            .unwrap();
    }

    async fn change_on_web(pool: &PgPool, table: &str, deleted_at: i64) {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE {table} SET deleted_at = $1, web_changed_at = $2"
        )))
        .bind(deleted_at)
        .bind(WEB)
        .execute(pool)
        .await
        .unwrap();
    }

    async fn deleted_at(pool: &PgPool, table: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT deleted_at FROM {table}"
        )))
        .fetch_one(pool)
        .await
        .unwrap()
    }

    #[tokio::test]
    async fn phone_can_change_favourites_never_touched_on_web() {
        let Some(db) = setup().await else { return };

        // Zero timestamps too: rows without a web change must behave as before.
        sync_favourites(&db.pool, category(0, 0), favourite(0, 9, 0)).await;
        sync_favourites(&db.pool, category(0, 0), favourite(0, 0, 0)).await;
        assert_eq!(deleted_at(&db.pool, "favourites").await, 0);

        cleanup(db).await;
    }

    #[tokio::test]
    async fn stale_phone_cannot_undo_web_removal_of_favourite() {
        let Some(db) = setup().await else { return };
        sync_favourites(&db.pool, category(1, 0), favourite(1, 0, 0)).await;
        change_on_web(&db.pool, "favourites", WEB).await;

        sync_favourites(&db.pool, category(1, 0), favourite(1, 0, 0)).await;
        assert_eq!(deleted_at(&db.pool, "favourites").await, WEB);

        // Added again on the phone after the web removal.
        sync_favourites(&db.pool, category(1, 0), favourite(WEB + 1, 0, 0)).await;
        assert_eq!(deleted_at(&db.pool, "favourites").await, 0);

        cleanup(db).await;
    }

    #[tokio::test]
    async fn stale_phone_cannot_undo_web_restore_of_favourite_and_category() {
        let Some(db) = setup().await else { return };
        sync_favourites(&db.pool, category(1, 2), favourite(1, 2, 0)).await;
        change_on_web(&db.pool, "favourites", 0).await;
        change_on_web(&db.pool, "categories", 0).await;

        sync_favourites(&db.pool, category(1, 2), favourite(1, 2, 0)).await;
        assert_eq!(deleted_at(&db.pool, "favourites").await, 0);
        assert_eq!(deleted_at(&db.pool, "categories").await, 0);

        // Other edits to a restored row still work.
        sync_favourites(&db.pool, category(1, 0), favourite(1, 0, 7)).await;
        let sort_key: i32 = sqlx::query_scalar("SELECT sort_key FROM favourites")
            .fetch_one(&db.pool)
            .await
            .unwrap();
        assert_eq!(sort_key, 7);

        // Deleted on the phone after the restore.
        sync_favourites(&db.pool, category(1, WEB + 1), favourite(1, WEB + 1, 0)).await;
        assert_eq!(deleted_at(&db.pool, "favourites").await, WEB + 1);
        assert_eq!(deleted_at(&db.pool, "categories").await, WEB + 1);

        cleanup(db).await;
    }

    #[tokio::test]
    async fn stale_phone_cannot_undo_web_change_to_history() {
        let Some(db) = setup().await else { return };
        sync_history(&db.pool, 1, 2, 0).await;
        change_on_web(&db.pool, "history", WEB).await;

        sync_history(&db.pool, 1, 2, 0).await;
        assert_eq!(deleted_at(&db.pool, "history").await, WEB);

        // Read again on the phone after the web removal.
        sync_history(&db.pool, 1, WEB + 1, 0).await;
        assert_eq!(deleted_at(&db.pool, "history").await, 0);

        cleanup(db).await;
    }
}
