use std::{
    collections::{BTreeMap, HashSet},
    time::Duration,
};

use async_trait::async_trait;
use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder};
use tracing::{Level, instrument};

use crate::domain::{
    backup::{model::ImportChanges, port::BackupRepository},
    category::model::Category,
    error::DomainError,
    favourite::model::Favourite,
    history::model::History,
    manga::model::Manga,
    tag::model::Tag,
};
use crate::infrastructure::postgres::{
    error::map_sqlx_error,
    sync::{DEADLOCK_BACKOFF_BASE_MS, MAX_DEADLOCK_RETRIES, is_sqlx_deadlock},
};

const CHUNK_SIZE: usize = 300;

pub struct PostgreSQLBackupRepository {
    pub pool: PgPool,
}

#[async_trait]
impl BackupRepository for PostgreSQLBackupRepository {
    #[instrument(name = "repository::import_backup", skip_all, level = Level::DEBUG, err(level = Level::ERROR))]
    async fn import(&self, changes: ImportChanges, now: i64) -> Result<(), DomainError> {
        let mut attempts = 0;
        loop {
            match import_transaction(&self.pool, &changes, now).await {
                Err(error) if is_sqlx_deadlock(&error) && attempts + 1 < MAX_DEADLOCK_RETRIES => {
                    let backoff_ms = DEADLOCK_BACKOFF_BASE_MS * 2_u64.pow(attempts);
                    tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
                    attempts += 1;
                }
                result => return result.map_err(map_sqlx_error),
            }
        }
    }
}

// The conflict clauses re-check the stored row, because a phone may have
// synced after the changes were worked out.
async fn import_transaction(
    pool: &PgPool,
    changes: &ImportChanges,
    now: i64,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    let new_manga = insert_missing_manga(&mut tx, &changes.manga).await?;

    // Existing manga keep their tags, so only new ones are linked.
    let links: Vec<(i64, &Tag)> = changes
        .manga_tags
        .iter()
        .filter(|manga_tag| new_manga.contains(&manga_tag.manga_id))
        .map(|manga_tag| (manga_tag.manga_id, &manga_tag.tag))
        .collect();
    insert_missing_tags(&mut tx, &links).await?;

    restore_categories(&mut tx, &changes.categories, now).await?;
    restore_favourites(&mut tx, &changes.favourites, now).await?;
    merge_history(&mut tx, &changes.history, now).await?;

    tx.commit().await
}

/// Returns the IDs that weren't there before.
async fn insert_missing_manga(
    conn: &mut PgConnection,
    manga: &[Manga],
) -> Result<HashSet<i64>, sqlx::Error> {
    let mut inserted = HashSet::new();
    for chunk in manga.chunks(CHUNK_SIZE) {
        let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
            "INSERT INTO mangas (id, title, alt_title, url, public_url, rating, nsfw, content_rating, cover_url, large_cover_url, state, author, source)",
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
        builder.push(" ON CONFLICT (id) DO NOTHING RETURNING id");
        inserted.extend(
            builder
                .build_query_scalar::<i64>()
                .fetch_all(&mut *conn)
                .await?,
        );
    }

    Ok(inserted)
}

async fn insert_missing_tags(
    conn: &mut PgConnection,
    links: &[(i64, &Tag)],
) -> Result<(), sqlx::Error> {
    let tags: BTreeMap<i64, &Tag> = links.iter().map(|(_, tag)| (tag.id, *tag)).collect();
    for chunk in tags.into_values().collect::<Vec<_>>().chunks(CHUNK_SIZE) {
        let mut builder: QueryBuilder<Postgres> =
            QueryBuilder::new("INSERT INTO tags (id, title, key, source, pinned)");
        builder.push_values(chunk, |mut b, tag| {
            b.push_bind(tag.id)
                .push_bind(&tag.title)
                .push_bind(&tag.key)
                .push_bind(&tag.source)
                .push_bind(tag.pinned);
        });
        builder.push(" ON CONFLICT (id) DO NOTHING");
        builder.build().execute(&mut *conn).await?;
    }

    for chunk in links.chunks(CHUNK_SIZE) {
        let mut builder: QueryBuilder<Postgres> =
            QueryBuilder::new("INSERT INTO manga_tags (manga_id, tag_id)");
        builder.push_values(chunk, |mut b, (manga_id, tag)| {
            b.push_bind(*manga_id).push_bind(tag.id);
        });
        builder.push(" ON CONFLICT DO NOTHING");
        builder.build().execute(&mut *conn).await?;
    }

    Ok(())
}

async fn restore_categories(
    conn: &mut PgConnection,
    categories: &[Category],
    now: i64,
) -> Result<(), sqlx::Error> {
    for chunk in categories.chunks(CHUNK_SIZE) {
        let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
            r#"INSERT INTO categories (id, created_at, sort_key, title, "order", user_id, track, show_in_lib, deleted_at, web_changed_at)"#,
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
                .push_bind(0_i64)
                .push_bind(now);
        });
        builder.push(
            r#"
                ON CONFLICT (id, user_id)
                DO UPDATE SET
                    deleted_at = 0,
                    web_changed_at = EXCLUDED.web_changed_at
                WHERE categories.deleted_at <> 0
            "#,
        );
        builder.build().execute(&mut *conn).await?;
    }

    Ok(())
}

async fn restore_favourites(
    conn: &mut PgConnection,
    favourites: &[Favourite],
    now: i64,
) -> Result<(), sqlx::Error> {
    for chunk in favourites.chunks(CHUNK_SIZE) {
        let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
            "INSERT INTO favourites (manga_id, category_id, user_id, sort_key, created_at, deleted_at, pinned, web_changed_at)",
        );
        builder.push_values(chunk, |mut b, favourite| {
            b.push_bind(favourite.manga_id)
                .push_bind(favourite.category_id)
                .push_bind(favourite.user_id)
                .push_bind(favourite.sort_key)
                .push_bind(favourite.created_at)
                .push_bind(0_i64)
                .push_bind(favourite.pinned)
                .push_bind(now);
        });
        builder.push(
            r#"
                ON CONFLICT (manga_id, user_id, category_id)
                DO UPDATE SET
                    deleted_at = 0,
                    web_changed_at = EXCLUDED.web_changed_at
                WHERE favourites.deleted_at <> 0
            "#,
        );
        builder.build().execute(&mut *conn).await?;
    }

    Ok(())
}

async fn merge_history(
    conn: &mut PgConnection,
    history: &[History],
    now: i64,
) -> Result<(), sqlx::Error> {
    for chunk in history.chunks(CHUNK_SIZE) {
        let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
            "INSERT INTO history (manga_id, created_at, updated_at, chapter_id, page, scroll, percent, chapters, deleted_at, user_id, web_changed_at)",
        );
        builder.push_values(chunk, |mut b, item| {
            b.push_bind(item.manga_id)
                .push_bind(item.created_at)
                .push_bind(item.updated_at)
                .push_bind(item.chapter_id)
                .push_bind(item.page)
                .push_bind(item.scroll)
                .push_bind(item.percent)
                .push_bind(item.chapters)
                .push_bind(0_i64)
                .push_bind(item.user_id)
                .push_bind(now);
        });
        // The newer reading position wins. A deleted row comes back either way.
        builder.push(" ON CONFLICT (manga_id, user_id) DO UPDATE SET ");
        for column in [
            "created_at",
            "updated_at",
            "chapter_id",
            "page",
            "scroll",
            "percent",
            "chapters",
        ] {
            builder.push(format_args!(
                "{column} = CASE WHEN EXCLUDED.updated_at > history.updated_at \
                 THEN EXCLUDED.{column} ELSE history.{column} END, "
            ));
        }
        builder.push(
            r#"
                    deleted_at = 0,
                    web_changed_at = CASE WHEN history.deleted_at <> 0
                        THEN EXCLUDED.web_changed_at ELSE history.web_changed_at END
                WHERE history.deleted_at <> 0 OR EXCLUDED.updated_at > history.updated_at
            "#,
        );
        builder.build().execute(&mut *conn).await?;
    }

    Ok(())
}
