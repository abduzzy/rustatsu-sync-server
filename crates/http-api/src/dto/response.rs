use std::collections::HashMap;
use std::sync::Arc;

use crate::dto::differences::{Differences, is_stored_option};
use crate::dto::request::{
    CategoryRequest, FavouriteRequest, HistoryRequest, MangaRequest, TagRequest,
    UserFavouriteRequest, UserHistoryRequest,
};
use rustatsu_core::application::{
    favourite::model::FavouriteResourceOutput,
    history::model::HistoryResourceOutput,
    manga::model::{ListMangaResourceOutput, MangaResourceOutput},
    tag::model::TagDto,
    text::{is_stored_form, limit},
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
    fn compare(&self, sent: &TagRequest, found: &mut Differences) {
        found.check(
            "tag.title",
            is_stored_form(&self.title, &sent.title, limit::TAG_TITLE),
        );
        found.check(
            "tag.key",
            is_stored_form(&self.key, &sent.key, limit::TAG_KEY),
        );
        found.check(
            "tag.source",
            is_stored_form(&self.source, &sent.source, limit::TAG_SOURCE),
        );
        found.check("tag.pinned", self.pinned == sent.pinned.unwrap_or(false));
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
    fn compare(&self, sent: &MangaRequest, found: &mut Differences) {
        let sent_nsfw = sent.nsfw.unwrap_or(false);
        let sent_content_rating = sent
            .content_rating
            .as_deref()
            .or_else(|| sent_nsfw.then_some("ADULT"));
        let text = |stored: &str, sent: &str| is_stored_form(stored, sent, limit::MANGA_TEXT);

        found.check("manga.title", text(&self.title, &sent.title));
        found.check(
            "manga.alt_title",
            is_stored_option(
                &self.alt_title,
                sent.alt_title.as_deref(),
                limit::MANGA_TEXT,
            ),
        );
        found.check("manga.url", text(&self.url, &sent.url));
        found.check("manga.public_url", text(&self.public_url, &sent.public_url));
        found.check("manga.rating", self.rating == sent.rating);
        found.check(
            "manga.nsfw",
            self.nsfw == (sent_nsfw || sent_content_rating == Some("ADULT")),
        );
        found.check(
            "manga.content_rating",
            is_stored_option(
                &self.content_rating,
                sent_content_rating,
                limit::MANGA_CONTENT_RATING,
            ),
        );
        found.check("manga.cover_url", text(&self.cover_url, &sent.cover_url));
        found.check(
            "manga.large_cover_url",
            is_stored_option(
                &self.large_cover_url,
                sent.large_cover_url.as_deref(),
                limit::MANGA_TEXT,
            ),
        );
        found.check(
            "manga.state",
            is_stored_option(&self.state, sent.state.as_deref(), limit::MANGA_STATE),
        );
        found.check(
            "manga.author",
            is_stored_option(&self.author, sent.author.as_deref(), limit::MANGA_AUTHOR),
        );
        found.check(
            "manga.source",
            is_stored_form(&self.source, &sent.source, limit::MANGA_SOURCE),
        );

        let mut stored_tags: Vec<&TagResponse> = self.tags.iter().map(|t| t.as_ref()).collect();
        let mut sent_tags: Vec<&TagRequest> = sent.tags.iter().collect();
        stored_tags.sort_by_key(|t| t.tag_id);
        sent_tags.sort_by_key(|t| t.tag_id);
        let same_tags = stored_tags
            .iter()
            .map(|t| t.tag_id)
            .eq(sent_tags.iter().map(|t| t.tag_id));
        found.check("manga.tags", same_tags);
        if same_tags {
            for (stored, sent) in stored_tags.iter().zip(sent_tags) {
                stored.compare(sent, found);
            }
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
    fn compare(&self, sent: &FavouriteRequest, found: &mut Differences) {
        self.manga.compare(&sent.manga, found);
        found.check("sort_key", self.sort_key == sent.sort_key);
        found.check("created_at", self.created_at == sent.created_at);
        found.check("deleted_at", self.deleted_at == sent.deleted_at);
        found.check("pinned", self.pinned == sent.pinned.unwrap_or(false));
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
    fn compare(&self, sent: &CategoryRequest, found: &mut Differences) {
        found.check("category.created_at", self.created_at == sent.created_at);
        found.check("category.sort_key", self.sort_key == sent.sort_key);
        found.check("category.track", self.track == sent.track);
        found.check("category.show_in_lib", self.show_in_lib == sent.show_in_lib);
        found.check("category.deleted_at", self.deleted_at == sent.deleted_at);
        found.check(
            "category.title",
            is_stored_form(&self.title, &sent.title, limit::CATEGORY_TITLE),
        );
        found.check(
            "category.order",
            is_stored_form(&self.order, &sent.order, limit::CATEGORY_ORDER),
        );
    }
}

#[derive(Serialize, Deserialize)]
pub struct UserFavouriteResponse {
    pub categories: Vec<CategoryResponse>,
    pub favourites: Vec<FavouriteResponse>,
    pub timestamp: i64,
}

impl UserFavouriteResponse {
    /// What the phone doesn't have yet. Empty means the upload matched.
    pub(crate) fn differences(&self, sent: &UserFavouriteRequest) -> Differences {
        let mut found = Differences::default();
        found.compare_lists(
            "categories",
            (&self.categories, |c| c.category_id),
            (&sent.categories, |c| c.category_id),
            CategoryResponse::compare,
        );
        found.compare_lists(
            "favourites",
            (&self.favourites, |f| (f.manga_id, f.category_id)),
            (&sent.favourites, |f| (f.manga_id, f.category_id)),
            FavouriteResponse::compare,
        );
        found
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
    fn compare(&self, sent: &HistoryRequest, found: &mut Differences) {
        self.manga.compare(&sent.manga, found);
        found.check("created_at", self.created_at == sent.created_at);
        found.check("updated_at", self.updated_at == sent.updated_at);
        found.check("chapter_id", self.chapter_id == sent.chapter_id);
        found.check("page", self.page == sent.page);
        found.check("scroll", self.scroll == sent.scroll);
        found.check("percent", self.percent == sent.percent);
        found.check("chapters", self.chapters == sent.chapters);
        found.check("deleted_at", self.deleted_at == sent.deleted_at);
    }
}

#[derive(Serialize, Deserialize)]
pub struct UserHistoryResponse {
    pub history: Vec<HistoryResponse>,
    pub timestamp: i64,
}

impl UserHistoryResponse {
    /// What the phone doesn't have yet. Empty means the upload matched.
    pub(crate) fn differences(&self, sent: &UserHistoryRequest) -> Differences {
        let mut found = Differences::default();
        found.compare_lists(
            "history",
            (&self.history, |h| h.manga_id),
            (&sent.history, |h| h.manga_id),
            HistoryResponse::compare,
        );
        found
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
