use crate::domain::{manga::model::Manga, manga_tag::model::MangaTagLink, tag::model::Tag};

pub struct History {
    pub manga_id: i64,
    /// Unix epoch milliseconds.
    pub created_at: i64,
    /// Unix epoch milliseconds.
    pub updated_at: i64,
    pub chapter_id: i64,
    pub page: i16,
    pub scroll: f32,
    pub percent: f32,
    pub chapters: i32,
    /// Unix epoch milliseconds; 0 when not deleted.
    pub deleted_at: i64,
    pub user_id: i64,
}

/// Payload for the atomic history sync ([`crate::domain::history::port::HistorySyncRepository`]).
pub struct HistorySyncData {
    pub manga: Vec<Manga>,
    pub tags: Vec<Tag>,
    pub manga_tags: Vec<MangaTagLink>,
    pub history: Vec<History>,
    /// Unix epoch milliseconds.
    pub sync_time: i64,
}
