//! JSON of `/api/v1`. IDs are strings, because JavaScript rounds numbers
//! above 2^53 and nearly all manga IDs are larger.

use rustatsu_core::application::{
    backup::model::{ImportSummary, SectionSummary},
    library::model::{
        CategoryOverview, FavouritesPage, LibraryFavourite, LibraryHistory, LibraryManga,
        LibraryStats, MangaReading, NamedCount, PAGE_SIZE, Page,
    },
};
use serde::{Serialize, Serializer};

fn as_string<S: Serializer>(id: &i64, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(id)
}

#[derive(Serialize)]
pub struct MangaSummary {
    #[serde(serialize_with = "as_string")]
    id: i64,
    title: String,
    author: Option<String>,
    source: String,
    cover_url: String,
    /// Such as `ONGOING`, as of the last upload.
    state: Option<String>,
    nsfw: bool,
}

impl From<LibraryManga> for MangaSummary {
    fn from(value: LibraryManga) -> Self {
        Self {
            id: value.id,
            title: value.title,
            author: value.author,
            source: value.source,
            cover_url: value.cover_url,
            state: value.state,
            nsfw: value.nsfw,
        }
    }
}

#[derive(Serialize)]
pub struct HistoryItem {
    manga: MangaSummary,
    updated_at: i64,
    /// 0 to 1; `null` when unknown.
    progress: Option<f32>,
    /// How many the manga has; `null` when unknown.
    chapters: Option<i32>,
}

fn known_progress(percent: f32) -> Option<f32> {
    (percent >= 0.0).then_some(percent.min(1.0))
}

fn known_chapters(chapters: i32) -> Option<i32> {
    (chapters > 0).then_some(chapters)
}

#[derive(Serialize)]
pub struct ReadingItem {
    first_read_at: i64,
    last_read_at: i64,
    progress: Option<f32>,
    chapters: Option<i32>,
}

#[derive(Serialize)]
pub struct CategoryName {
    #[serde(serialize_with = "as_string")]
    id: i64,
    title: String,
}

#[derive(Serialize)]
pub struct Reading {
    /// `null` when the manga isn't in the history.
    history: Option<ReadingItem>,
    categories: Vec<CategoryName>,
}

impl From<MangaReading> for Reading {
    fn from(value: MangaReading) -> Self {
        Self {
            history: value.history.map(|item| ReadingItem {
                first_read_at: item.created_at,
                last_read_at: item.updated_at,
                progress: known_progress(item.percent),
                chapters: known_chapters(item.chapters),
            }),
            categories: value
                .categories
                .into_iter()
                .map(|category| CategoryName {
                    id: category.id,
                    title: category.title,
                })
                .collect(),
        }
    }
}

#[derive(Serialize)]
pub struct HistoryList {
    history: Vec<HistoryItem>,
    page: i64,
    page_size: i64,
    total: i64,
}

impl From<Page<LibraryHistory>> for HistoryList {
    fn from(value: Page<LibraryHistory>) -> Self {
        Self {
            history: value
                .items
                .into_iter()
                .map(|item| HistoryItem {
                    manga: item.manga.into(),
                    updated_at: item.updated_at,
                    progress: known_progress(item.percent),
                    chapters: known_chapters(item.chapters),
                })
                .collect(),
            page: value.page,
            page_size: PAGE_SIZE,
            total: value.total,
        }
    }
}

#[derive(Serialize)]
pub struct CoverItem {
    title: String,
    cover_url: String,
}

#[derive(Serialize)]
pub struct CategoryItem {
    #[serde(serialize_with = "as_string")]
    id: i64,
    title: String,
    track: bool,
    show_in_lib: bool,
    count: i64,
    /// The first three manga.
    covers: Vec<CoverItem>,
}

#[derive(Serialize)]
pub struct CategoryList {
    categories: Vec<CategoryItem>,
}

impl From<Vec<CategoryOverview>> for CategoryList {
    fn from(value: Vec<CategoryOverview>) -> Self {
        Self {
            categories: value
                .into_iter()
                .map(|item| CategoryItem {
                    id: item.category.id,
                    title: item.category.title,
                    track: item.category.track,
                    show_in_lib: item.category.show_in_lib,
                    count: item.count,
                    covers: item
                        .covers
                        .into_iter()
                        .map(|cover| CoverItem {
                            title: cover.title,
                            cover_url: cover.cover_url,
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

#[derive(Serialize)]
pub struct FavouriteItem {
    manga: MangaSummary,
    #[serde(serialize_with = "as_string")]
    category_id: i64,
    pinned: bool,
}

impl From<LibraryFavourite> for FavouriteItem {
    fn from(value: LibraryFavourite) -> Self {
        Self {
            manga: value.manga.into(),
            category_id: value.category_id,
            pinned: value.pinned,
        }
    }
}

#[derive(Serialize)]
pub struct FavouriteList {
    favourites: Vec<FavouriteItem>,
    page: i64,
    page_size: i64,
    total: i64,
    /// Lower than `total` when a manga is in several categories.
    manga_count: i64,
}

impl From<FavouritesPage> for FavouriteList {
    fn from(value: FavouritesPage) -> Self {
        Self {
            favourites: value.favourites.items.into_iter().map(Into::into).collect(),
            page: value.favourites.page,
            page_size: PAGE_SIZE,
            total: value.favourites.total,
            manga_count: value.manga_count,
        }
    }
}

#[derive(Serialize)]
pub struct CountItem {
    name: String,
    count: i64,
}

impl From<NamedCount> for CountItem {
    fn from(value: NamedCount) -> Self {
        Self {
            name: value.name,
            count: value.count,
        }
    }
}

#[derive(Serialize)]
pub struct StatusCounts {
    finished: i64,
    reading: i64,
    opened: i64,
    unknown: i64,
}

#[derive(Serialize)]
pub struct Stats {
    favourite_manga: i64,
    unread_favourites: i64,
    history_synced_at: Option<i64>,
    favourites_synced_at: Option<i64>,
    status: StatusCounts,
    months: Vec<i64>,
    sources: Vec<CountItem>,
    authors: Vec<CountItem>,
    tags: Vec<CountItem>,
}

impl From<LibraryStats> for Stats {
    fn from(value: LibraryStats) -> Self {
        let history = value.history;
        Self {
            favourite_manga: value.favourite_manga,
            unread_favourites: value.unread_favourites,
            history_synced_at: value.synced_at.history,
            favourites_synced_at: value.synced_at.favourites,
            status: StatusCounts {
                finished: history.status.finished,
                reading: history.status.reading,
                opened: history.status.opened,
                unknown: history.status.unknown,
            },
            months: history.months,
            sources: history.sources.into_iter().map(Into::into).collect(),
            authors: history.authors.into_iter().map(Into::into).collect(),
            tags: history.tags.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Serialize)]
pub struct SectionCounts {
    added: usize,
    updated: usize,
    restored: usize,
    unchanged: usize,
}

impl From<SectionSummary> for SectionCounts {
    fn from(value: SectionSummary) -> Self {
        Self {
            added: value.added,
            updated: value.updated,
            restored: value.restored,
            unchanged: value.unchanged,
        }
    }
}

#[derive(Serialize)]
pub struct ImportResult {
    created_at: Option<i64>,
    history: SectionCounts,
    categories: SectionCounts,
    favourites: SectionCounts,
    favourites_without_category: usize,
    skipped_sections: Vec<String>,
}

impl From<ImportSummary> for ImportResult {
    fn from(value: ImportSummary) -> Self {
        Self {
            created_at: value.created_at,
            history: value.history.into(),
            categories: value.categories.into(),
            favourites: value.favourites.into(),
            favourites_without_category: value.favourites_without_category,
            skipped_sections: value.skipped_sections,
        }
    }
}
