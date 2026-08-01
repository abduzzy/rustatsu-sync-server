use async_trait::async_trait;

use crate::domain::{error::DomainError, manga_tag::model::MangaTag, tag::model::Tag};

#[async_trait]
pub trait TagRepository: Send + Sync {
    async fn insert(&self, tags: Vec<Tag>) -> Result<(), DomainError>;
    async fn list_by_manga_ids(&self, manga_ids: &[i64]) -> Result<Vec<MangaTag>, DomainError>;
}
