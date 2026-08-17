//! JSON of `/api/v1`. IDs are strings, because JavaScript rounds numbers
//! above 2^53 and nearly all manga IDs are larger.

use rustatsu_core::application::{
    backup::model::{ImportSummary, SectionSummary},
    category::model::CategoryDto,
    library::model::{FavouritesOutput, LibraryFavourite, LibraryHistory, LibraryManga},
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
}

#[derive(Serialize)]
pub struct HistoryList {
    history: Vec<HistoryItem>,
}

impl From<Vec<LibraryHistory>> for HistoryList {
    fn from(value: Vec<LibraryHistory>) -> Self {
        Self {
            history: value
                .into_iter()
                .map(|item| HistoryItem {
                    manga: item.manga.into(),
                    updated_at: item.updated_at,
                    progress: (item.percent >= 0.0).then_some(item.percent.min(1.0)),
                })
                .collect(),
        }
    }
}

#[derive(Serialize)]
pub struct CategoryItem {
    #[serde(serialize_with = "as_string")]
    id: i64,
    title: String,
    track: bool,
    show_in_lib: bool,
}

impl From<CategoryDto> for CategoryItem {
    fn from(value: CategoryDto) -> Self {
        Self {
            id: value.id,
            title: value.title,
            track: value.track,
            show_in_lib: value.show_in_lib,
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
    categories: Vec<CategoryItem>,
    favourites: Vec<FavouriteItem>,
}

impl From<FavouritesOutput> for FavouriteList {
    fn from(value: FavouritesOutput) -> Self {
        Self {
            categories: value.categories.into_iter().map(Into::into).collect(),
            favourites: value.favourites.into_iter().map(Into::into).collect(),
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
