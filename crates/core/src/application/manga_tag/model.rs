use crate::application::tag::model::TagDto;
use crate::domain::manga_tag::model::{MangaTag, MangaTagLink};

/// A tag attached to a manga (output DTO).
pub struct MangaTagDto {
    pub manga_id: i64,
    pub tag: TagDto,
}

impl From<MangaTag> for MangaTagDto {
    fn from(value: MangaTag) -> Self {
        MangaTagDto {
            manga_id: value.manga_id,
            tag: value.tag.into(),
        }
    }
}

impl From<MangaTagDto> for MangaTag {
    fn from(value: MangaTagDto) -> Self {
        MangaTag {
            manga_id: value.manga_id,
            tag: value.tag.into(),
        }
    }
}

/// A raw `manga_tags` join-table row (input DTO).
pub struct MangaTagLinkDto {
    pub manga_id: i64,
    pub tag_id: i64,
}

impl From<MangaTagLinkDto> for MangaTagLink {
    fn from(value: MangaTagLinkDto) -> Self {
        MangaTagLink {
            manga_id: value.manga_id,
            tag_id: value.tag_id,
        }
    }
}
