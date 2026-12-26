use crate::application::category::model::CategoryDto;
pub use crate::domain::library::model::{
    Cover, FavouriteCount, HistoryStats, LibraryFavourite, LibraryFilter, LibraryHistory,
    LibraryManga, NamedCount, ReadingStatus, Slice,
};

/// Divides evenly into rows of 2, 3, 4, 5 and 6.
pub const PAGE_SIZE: i64 = 60;

pub struct Page<T> {
    pub items: Vec<T>,
    /// From 1. The last page when a later one was asked for.
    pub page: i64,
    /// Rows on all pages together.
    pub total: i64,
}

pub struct FavouritesPage {
    pub favourites: Page<LibraryFavourite>,
    pub manga_count: i64,
}

pub struct CategoryOverview {
    pub category: CategoryDto,
    pub count: i64,
    pub covers: Vec<Cover>,
}

pub struct LibraryStats {
    pub history: HistoryStats,
    pub favourite_manga: i64,
}
