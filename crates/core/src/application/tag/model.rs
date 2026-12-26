use std::sync::Arc;

use crate::application::{
    error::ApplicationError,
    manga_tag::model::MangaTagDto,
    text::{limit, truncate_field},
};
use crate::domain::tag::model::Tag;
use crate::domain::tag::port::TagRepository;

pub struct TagDto {
    pub id: i64,
    pub title: String,
    pub key: String,
    pub source: String,
    pub pinned: bool,
}

/// Fetch + map the tags for a set of manga ids in one place, instead of
/// duplicating the same repo call + `Into` mapping in every usecase.
pub async fn fetch_manga_tags(
    tag_repository: &Arc<dyn TagRepository>,
    manga_ids: &[i64],
) -> Result<Vec<MangaTagDto>, ApplicationError> {
    Ok(tag_repository
        .list_by_manga_ids(manga_ids)
        .await?
        .into_iter()
        .map(Into::into)
        .collect())
}

impl From<TagDto> for Tag {
    fn from(value: TagDto) -> Self {
        Tag {
            id: value.id,
            title: truncate_field("tag title", value.title, limit::TAG_TITLE),
            key: truncate_field("tag key", value.key, limit::TAG_KEY),
            source: truncate_field("tag source", value.source, limit::TAG_SOURCE),
            pinned: value.pinned,
        }
    }
}

impl From<Tag> for TagDto {
    fn from(value: Tag) -> Self {
        TagDto {
            id: value.id,
            title: value.title,
            key: value.key,
            source: value.source,
            pinned: value.pinned,
        }
    }
}
