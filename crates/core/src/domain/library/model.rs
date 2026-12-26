/// The part of a manga shown in lists.
pub struct LibraryManga {
    pub id: i64,
    pub title: String,
    pub author: Option<String>,
    pub source: String,
    pub cover_url: String,
    /// Such as `ONGOING`, as of the last upload.
    pub state: Option<String>,
    pub nsfw: bool,
}

pub struct LibraryHistory {
    pub manga: LibraryManga,
    /// Unix epoch milliseconds.
    pub updated_at: i64,
    /// 0 to 1, or negative when unknown.
    pub percent: f32,
    /// How many the manga has; zero or less when unknown.
    pub chapters: i32,
}

pub struct ReadingRecord {
    /// Unix epoch milliseconds.
    pub created_at: i64,
    pub updated_at: i64,
    /// 0 to 1, or negative when unknown.
    pub percent: f32,
    /// How many the manga has; zero or less when unknown.
    pub chapters: i32,
}

pub struct FavouriteCategory {
    pub id: i64,
    pub title: String,
}

/// What one reader did with one manga.
pub struct MangaReading {
    pub history: Option<ReadingRecord>,
    pub categories: Vec<FavouriteCategory>,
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

/// Which favourites to include, besides the `LibraryFilter`.
#[derive(Debug, Clone, Copy, Default)]
pub struct FavouriteScope {
    /// `None` for all categories.
    pub category_id: Option<i64>,
    /// Only manga that aren't in the history.
    pub unread: bool,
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

/// In Unix epoch milliseconds by the clock of the phone. `None` before the
/// first sync of that kind.
pub struct SyncTimes {
    pub history: Option<i64>,
    pub favourites: Option<i64>,
}

pub struct HistoryStats {
    pub status: ReadingStatus,
    /// One count for each given month start.
    pub months: Vec<i64>,
    /// Largest first.
    pub sources: Vec<NamedCount>,
    /// Largest first, limited to the top ones.
    pub authors: Vec<NamedCount>,
    /// Largest first, limited to the top ones.
    pub tags: Vec<NamedCount>,
}
