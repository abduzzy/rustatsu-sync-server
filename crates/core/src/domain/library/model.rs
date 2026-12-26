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

/// Which manga to include in a list or a count.
#[derive(Debug, Clone)]
pub struct LibraryFilter {
    /// Part of the title, author or source; empty for everything.
    pub search: String,
    pub show_nsfw: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Slice {
    pub limit: i64,
    pub offset: i64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct FavouriteCount {
    /// A manga in two categories is two rows.
    pub rows: i64,
    pub manga: i64,
}

pub struct CategoryContent {
    pub category_id: i64,
    pub count: i64,
    /// The first few, in display order.
    pub covers: Vec<Cover>,
}

pub struct Cover {
    pub title: String,
    pub cover_url: String,
}

pub struct NamedCount {
    pub name: String,
    pub count: i64,
}

#[derive(Default)]
pub struct ReadingStatus {
    pub finished: i64,
    pub reading: i64,
    pub opened: i64,
    pub unknown: i64,
}

pub struct HistoryStats {
    pub status: ReadingStatus,
    /// One count for each given month start.
    pub months: Vec<i64>,
    /// Largest first.
    pub sources: Vec<NamedCount>,
    /// Largest first, limited to the top ones.
    pub authors: Vec<NamedCount>,
}
