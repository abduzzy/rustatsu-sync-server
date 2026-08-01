use crate::domain::{
    error::DomainError,
    manga_tag::model::MangaTag,
    tag::{model::Tag, port::TagRepository},
};
use async_trait::async_trait;
use futures::TryStreamExt;
use sqlx::{PgPool, Postgres, QueryBuilder, Row};
use tracing::{Level, info, instrument};

use crate::infrastructure::postgres::error::map_sqlx_error;

pub struct PostgreSQLTagRepository {
    pub pool: PgPool,
}

#[async_trait]
impl TagRepository for PostgreSQLTagRepository {
    #[instrument(name = "repository::insert_tags", skip_all, level = Level::DEBUG, err(level = Level::ERROR))]
    async fn insert(&self, tags: Vec<Tag>) -> Result<(), DomainError> {
        info!("inserting {} tags", tags.len());

        let mut tx = self.pool.begin().await.map_err(map_sqlx_error)?;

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

            builder
                .build()
                .execute(&mut *tx)
                .await
                .map_err(map_sqlx_error)?;
        }

        tx.commit().await.map_err(map_sqlx_error)?;

        Ok(())
    }

    #[instrument(name = "repository::list_tags_by_manga_ids", skip_all, fields(manga_count = %manga_ids.len()), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn list_by_manga_ids(&self, manga_ids: &[i64]) -> Result<Vec<MangaTag>, DomainError> {
        if manga_ids.is_empty() {
            return Ok(Vec::new());
        }

        let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
            r#"
                SELECT 
                    manga_tags.manga_id, tags.id, tags.title, tags."key", tags.source, tags.pinned
                FROM manga_tags
                INNER JOIN tags ON manga_tags.tag_id = tags.id
                WHERE manga_tags.manga_id in (
            "#,
        );
        let mut builder_value_separator = builder.separated(", ");
        for id in manga_ids {
            builder_value_separator.push_bind(id);
        }
        builder_value_separator.push_unseparated(");");

        let mut tags_stream = builder.build().fetch(&self.pool);

        let mut manga_tags = Vec::new();
        while let Some(row) = tags_stream.try_next().await.map_err(map_sqlx_error)? {
            let manga_id: i64 = row.get("manga_id");
            manga_tags.push(MangaTag {
                manga_id,
                tag: Tag {
                    id: row.get("id"),
                    title: row.get("title"),
                    key: row.get("key"),
                    source: row.get("source"),
                    pinned: row.get("pinned"),
                },
            });
        }

        Ok(manga_tags)
    }
}
