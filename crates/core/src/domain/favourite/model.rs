use crate::domain::{
    category::model::Category, manga::model::Manga, manga_tag::model::MangaTagLink, tag::model::Tag,
};

pub struct Favourite {
    pub manga_id: i64,
    pub category_id: i64,
    pub user_id: i64,
    pub sort_key: i32,
    /// Unix epoch milliseconds.
    pub created_at: i64,
    /// Unix epoch milliseconds; 0 when not deleted.
    pub deleted_at: i64,
    pub pinned: bool,
}

/// Payload for the atomic favourite sync ([`crate::domain::favourite::port::FavouriteSyncRepository`]).
pub struct FavouriteSyncData {
    pub manga: Vec<Manga>,
    pub tags: Vec<Tag>,
    pub manga_tags: Vec<MangaTagLink>,
    pub categories: Vec<Category>,
    pub favourites: Vec<Favourite>,
    /// Unix epoch milliseconds.
    pub sync_time: i64,
}
