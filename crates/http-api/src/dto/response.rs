use std::collections::HashMap;
use std::sync::Arc;

use crate::dto::request::{
    CategoryRequest, FavouriteRequest, HistoryRequest, MangaRequest, TagRequest,
    UserFavouriteRequest, UserHistoryRequest,
};
use rustatsu_core::application::{
    favourite::model::FavouriteResourceOutput,
    history::model::HistoryResourceOutput,
    manga::model::{ListMangaResourceOutput, MangaResourceOutput},
    tag::model::TagDto,
};
use serde::{Deserialize, Serialize};
use tracing::{Level, instrument};

#[derive(Serialize, Deserialize)]
pub struct TagResponse {
    pub tag_id: i64,
    pub title: String,
    pub key: String,
    pub source: String,
    pub pinned: bool,
}

impl From<TagDto> for TagResponse {
    fn from(value: TagDto) -> Self {
        TagResponse {
            tag_id: value.id,
            title: value.title,
            key: value.key,
            source: value.source,
            pinned: value.pinned,
        }
    }
}

impl TagResponse {
    fn content_equals(&self, other: &TagRequest) -> bool {
        self.tag_id == other.tag_id
            && self.title == other.title
            && self.key == other.key
            && self.source == other.source
            && self.pinned == other.pinned.unwrap_or(false)
    }
}

#[derive(Serialize, Deserialize)]
pub struct MangaResponse {
    pub manga_id: i64,
    pub title: String,
    pub alt_title: Option<String>,
    pub url: String,
    pub public_url: String,
    pub rating: f32,
    pub nsfw: bool,
    pub content_rating: Option<String>,
    pub cover_url: String,
    pub large_cover_url: Option<String>,
    pub state: Option<String>,
    pub author: Option<String>,
    pub source: String,
    pub tags: Vec<Arc<TagResponse>>,
}

impl From<MangaResourceOutput> for MangaResponse {
    fn from(value: MangaResourceOutput) -> Self {
        let tags: Vec<Arc<TagResponse>> = value
            .tags
            .into_iter()
            .filter(|manga_tag| manga_tag.manga_id == value.manga.id)
            .map(|manga_tag| Arc::new(manga_tag.tag.into()))
            .collect();
        let nsfw = value.manga.is_nsfw();

        MangaResponse {
            manga_id: value.manga.id,
            title: value.manga.title,
            alt_title: value.manga.alt_title,
            url: value.manga.url,
            public_url: value.manga.public_url,
            rating: value.manga.rating,
            nsfw,
            content_rating: value.manga.content_rating,
            cover_url: value.manga.cover_url,
            large_cover_url: value.manga.large_cover_url,
            state: value.manga.state,
            author: value.manga.author,
            source: value.manga.source,
            tags,
        }
    }
}

impl MangaResponse {
    fn content_equals(&self, other: &MangaRequest) -> bool {
        let other_nsfw = other.nsfw.unwrap_or(false);
        let other_content_rating = other
            .content_rating
            .clone()
            .or_else(|| other_nsfw.then_some("ADULT".to_string()));
        let derived_nsfw = other_nsfw || other_content_rating.as_deref() == Some("ADULT");

        self.manga_id == other.manga_id
            && self.title == other.title
            && self.alt_title == other.alt_title
            && self.url == other.url
            && self.public_url == other.public_url
            && self.rating == other.rating
            && self.nsfw == derived_nsfw
            && self.content_rating == other_content_rating
            && self.cover_url == other.cover_url
            && self.large_cover_url == other.large_cover_url
            && self.state == other.state
            && self.author == other.author
            && self.source == other.source
            && {
                let mut self_tags: Vec<&TagResponse> =
                    self.tags.iter().map(|t| t.as_ref()).collect();
                let mut other_tags: Vec<&TagRequest> = other.tags.iter().collect();
                self_tags.sort_by_key(|t| t.tag_id);
                other_tags.sort_by_key(|t| t.tag_id);
                self_tags.len() == other_tags.len()
                    && self_tags
                        .iter()
                        .zip(other_tags.iter())
                        .all(|(a, b)| a.content_equals(b))
            }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct FavouriteResponse {
    pub manga_id: i64,
    pub manga: Arc<MangaResponse>,
    pub category_id: i64,
    pub sort_key: i32,
    pub created_at: i64,
    pub deleted_at: i64,
    pub pinned: bool,
}

impl FavouriteResponse {
    pub(crate) fn content_equals(&self, other: &FavouriteRequest) -> bool {
        self.manga_id == other.manga_id
            && self.manga.content_equals(&other.manga)
            && self.category_id == other.category_id
            && self.sort_key == other.sort_key
            && self.created_at == other.created_at
            && self.deleted_at == other.deleted_at
            && self.pinned == other.pinned.unwrap_or(false)
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct CategoryResponse {
    pub category_id: i64,
    pub created_at: i64,
    pub sort_key: i32,
    pub track: bool,
    pub show_in_lib: bool,
    pub deleted_at: i64,
    pub title: String,
    pub order: String,
}

impl CategoryResponse {
    pub(crate) fn content_equals(&self, other: &CategoryRequest) -> bool {
        self.category_id == other.category_id
            && self.created_at == other.created_at
            && self.sort_key == other.sort_key
            && self.track == other.track
            && self.show_in_lib == other.show_in_lib
            && self.deleted_at == other.deleted_at
            && self.title == other.title
            && self.order == other.order
    }
}

#[derive(Serialize, Deserialize)]
pub struct UserFavouriteResponse {
    pub categories: Vec<CategoryResponse>,
    pub favourites: Vec<FavouriteResponse>,
    pub timestamp: i64,
}

impl UserFavouriteResponse {
    pub(crate) fn content_equals(&self, other: &UserFavouriteRequest) -> bool {
        let mut self_cats = self.categories.clone();
        let mut other_cats = other.categories.clone();
        self_cats.sort_by_key(|c| c.category_id);
        other_cats.sort_by_key(|c| c.category_id);

        let mut self_favs = self.favourites.clone();
        let mut other_favs = other.favourites.clone();
        self_favs.sort_by_key(|f| (f.manga_id, f.category_id));
        other_favs.sort_by_key(|f| (f.manga_id, f.category_id));

        self_cats.len() == other_cats.len()
            && self_cats
                .iter()
                .zip(other_cats.iter())
                .all(|(a, b)| a.content_equals(b))
            && self_favs.len() == other_favs.len()
            && self_favs
                .iter()
                .zip(other_favs.iter())
                .all(|(a, b)| a.content_equals(b))
    }
}

impl From<FavouriteResourceOutput> for UserFavouriteResponse {
    #[instrument(name = "shared::transform_dto_to_user_favourite_response", skip_all, level = Level::DEBUG)]
    fn from(value: FavouriteResourceOutput) -> Self {
        // Group tags by manga_id once (O(M+T)) instead of repeated O(M×T) filters.
        let mut tags_by_manga: HashMap<i64, Vec<Arc<TagResponse>>> = HashMap::new();
        for manga_tag in value.manga_tags {
            tags_by_manga
                .entry(manga_tag.manga_id)
                .or_default()
                .push(Arc::new(manga_tag.tag.into()));
        }

        let manga_responses: Vec<Arc<MangaResponse>> = value
            .manga
            .into_iter()
            .map(|m| {
                let tags: Vec<Arc<TagResponse>> =
                    tags_by_manga.get(&m.id).cloned().unwrap_or_default();
                let nsfw = m.is_nsfw();

                Arc::new(MangaResponse {
                    manga_id: m.id,
                    title: m.title,
                    alt_title: m.alt_title,
                    url: m.url,
                    public_url: m.public_url,
                    rating: m.rating,
                    nsfw,
                    content_rating: m.content_rating,
                    cover_url: m.cover_url,
                    large_cover_url: m.large_cover_url,
                    state: m.state,
                    author: m.author,
                    source: m.source,
                    tags,
                })
            })
            .collect();

        let manga_by_id: HashMap<i64, Arc<MangaResponse>> = manga_responses
            .iter()
            .map(|m| (m.manga_id, m.clone()))
            .collect();

        let category_responses: Vec<CategoryResponse> = value
            .categories
            .into_iter()
            .map(|c| CategoryResponse {
                category_id: c.id,
                created_at: c.created_at,
                sort_key: c.sort_key,
                title: c.title,
                order: c.order,
                deleted_at: c.deleted_at,
                track: c.track,
                show_in_lib: c.show_in_lib,
            })
            .collect();

        // Look up the manga instead of `.filter().any()` + `.find().unwrap()`.
        let favourite_responses: Vec<FavouriteResponse> = value
            .favourites
            .into_iter()
            .filter_map(|f| {
                let manga = manga_by_id.get(&f.manga_id)?;
                Some(FavouriteResponse {
                    manga_id: f.manga_id,
                    manga: manga.clone(),
                    category_id: f.category_id,
                    sort_key: f.sort_key,
                    created_at: f.created_at,
                    deleted_at: f.deleted_at,
                    pinned: f.pinned,
                })
            })
            .collect();

        UserFavouriteResponse {
            categories: category_responses,
            favourites: favourite_responses,
            timestamp: value.sync_time,
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct HistoryResponse {
    pub manga_id: i64,
    pub manga: Arc<MangaResponse>,
    pub created_at: i64,
    pub updated_at: i64,
    pub chapter_id: i64,
    pub page: i16,
    pub scroll: f32,
    pub percent: f32,
    pub chapters: i32,
    pub deleted_at: i64,
}

impl HistoryResponse {
    pub(crate) fn content_equals(&self, other: &HistoryRequest) -> bool {
        self.manga_id == other.manga_id
            && self.manga.content_equals(&other.manga)
            && self.created_at == other.created_at
            && self.updated_at == other.updated_at
            && self.chapter_id == other.chapter_id
            && self.page == other.page
            && self.scroll == other.scroll
            && self.percent == other.percent
            && self.chapters == other.chapters
            && self.deleted_at == other.deleted_at
    }
}

#[derive(Serialize, Deserialize)]
pub struct UserHistoryResponse {
    pub history: Vec<HistoryResponse>,
    pub timestamp: i64,
}

impl UserHistoryResponse {
    pub(crate) fn content_equals(&self, other: &UserHistoryRequest) -> bool {
        let mut self_hist = self.history.clone();
        let mut other_hist = other.history.clone();
        self_hist.sort_by_key(|h| h.manga_id);
        other_hist.sort_by_key(|h| h.manga_id);

        self_hist.len() == other_hist.len()
            && self_hist
                .iter()
                .zip(other_hist.iter())
                .all(|(a, b)| a.content_equals(b))
    }
}

impl From<HistoryResourceOutput> for UserHistoryResponse {
    #[instrument(name = "shared::transform_dto_to_user_history_response", skip_all, level = Level::DEBUG)]
    fn from(value: HistoryResourceOutput) -> Self {
        // Group tags by manga_id once (O(M+T)) instead of repeated O(M×T) filters.
        let mut tags_by_manga: HashMap<i64, Vec<Arc<TagResponse>>> = HashMap::new();
        for manga_tag in value.manga_tags {
            tags_by_manga
                .entry(manga_tag.manga_id)
                .or_default()
                .push(Arc::new(manga_tag.tag.into()));
        }

        let manga_responses: Vec<Arc<MangaResponse>> = value
            .manga
            .into_iter()
            .map(|m| {
                let tags: Vec<Arc<TagResponse>> =
                    tags_by_manga.get(&m.id).cloned().unwrap_or_default();
                let nsfw = m.is_nsfw();

                Arc::new(MangaResponse {
                    manga_id: m.id,
                    title: m.title,
                    alt_title: m.alt_title,
                    url: m.url,
                    public_url: m.public_url,
                    rating: m.rating,
                    nsfw,
                    content_rating: m.content_rating,
                    cover_url: m.cover_url,
                    large_cover_url: m.large_cover_url,
                    state: m.state,
                    author: m.author,
                    source: m.source,
                    tags,
                })
            })
            .collect();

        let manga_by_id: HashMap<i64, Arc<MangaResponse>> = manga_responses
            .iter()
            .map(|m| (m.manga_id, m.clone()))
            .collect();

        // Look up the manga instead of `.filter().any()` + `.find().unwrap()`.
        let history_responses: Vec<HistoryResponse> = value
            .history
            .into_iter()
            .filter_map(|history_dto| {
                let manga = manga_by_id.get(&history_dto.manga_id)?;
                Some(HistoryResponse {
                    manga_id: history_dto.manga_id,
                    manga: manga.clone(),
                    created_at: history_dto.created_at,
                    updated_at: history_dto.updated_at,
                    chapter_id: history_dto.chapter_id,
                    page: history_dto.page,
                    scroll: history_dto.scroll,
                    percent: history_dto.percent,
                    chapters: history_dto.chapters,
                    deleted_at: history_dto.deleted_at,
                })
            })
            .collect();

        UserHistoryResponse {
            history: history_responses,
            timestamp: value.sync_time,
        }
    }
}

#[instrument(name = "shared::transform_dto_to_manga_list_response", skip_all, level = Level::DEBUG)]
pub fn list_manga_resource_to_list_manga_response(
    list_manga_resource: ListMangaResourceOutput,
) -> Vec<MangaResponse> {
    // Group tags by manga_id once (O(M+T)) instead of repeated O(M×T) filters.
    let mut tags_by_manga: HashMap<i64, Vec<Arc<TagResponse>>> = HashMap::new();
    for manga_tag in list_manga_resource.manga_tags {
        tags_by_manga
            .entry(manga_tag.manga_id)
            .or_default()
            .push(Arc::new(manga_tag.tag.into()));
    }

    let manga_responses: Vec<MangaResponse> = list_manga_resource
        .manga
        .into_iter()
        .map(|m| {
            let tags: Vec<Arc<TagResponse>> = tags_by_manga.get(&m.id).cloned().unwrap_or_default();
            let nsfw = m.is_nsfw();

            MangaResponse {
                manga_id: m.id,
                title: m.title,
                alt_title: m.alt_title,
                url: m.url,
                public_url: m.public_url,
                rating: m.rating,
                nsfw,
                content_rating: m.content_rating,
                cover_url: m.cover_url,
                large_cover_url: m.large_cover_url,
                state: m.state,
                author: m.author,
                source: m.source,
                tags,
            }
        })
        .collect();

    manga_responses
}
