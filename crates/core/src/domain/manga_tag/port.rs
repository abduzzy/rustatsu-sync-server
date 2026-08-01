use async_trait::async_trait;

use crate::domain::{error::DomainError, manga_tag::model::MangaTagLink};

#[async_trait]
pub trait MangaTagRepository: Send + Sync {
    async fn insert(&self, manga_tags: Vec<MangaTagLink>) -> Result<(), DomainError>;
}
