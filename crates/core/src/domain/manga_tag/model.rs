use crate::domain::tag::model::Tag;

/// A tag attached to a manga. Typed replacement for the former `(i64, Tag)`
/// join tuples, matching the legacy `MangaTag` model.
pub struct MangaTag {
    pub manga_id: i64,
    pub tag: Tag,
}

/// A raw `manga_tags` join-table row, used by the sync insert.
pub struct MangaTagLink {
    pub manga_id: i64,
    pub tag_id: i64,
}
