/// The part of a manga shown in lists.
pub struct LibraryManga {
    pub id: i64,
    pub title: String,
    pub author: Option<String>,
    pub source: String,
    pub cover_url: String,
    pub nsfw: bool,
}

pub struct LibraryHistory {
    pub manga: LibraryManga,
    /// Unix epoch milliseconds.
    pub updated_at: i64,
    /// 0 to 1, or negative when unknown.
    pub percent: f32,
}

pub struct LibraryFavourite {
    pub manga: LibraryManga,
    pub category_id: i64,
    pub pinned: bool,
}
