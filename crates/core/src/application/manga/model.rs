use crate::application::text::{limit, truncate_field};
use crate::domain::manga::model::{Manga, MangaPagination};

use crate::application::manga_tag::model::MangaTagDto;

pub struct MangaDto {
    pub id: i64,
    pub title: String,
    pub alt_title: Option<String>,
    pub url: String,
    pub public_url: String,
    pub rating: f32,
    pub content_rating: Option<String>,
    pub nsfw: bool,
    pub cover_url: String,
    pub large_cover_url: Option<String>,
    pub state: Option<String>,
    pub author: Option<String>,
    pub source: String,
}

// Single source of truth for the `nsfw`/`content_rating` pair. A manga is
// NSFW if either flag says so, so response mapping can never drift between the
// two (e.g. `content_rating == "ADULT"` while `nsfw == false`).
impl MangaDto {
    pub fn is_nsfw(&self) -> bool {
        self.nsfw || self.content_rating.as_deref() == Some("ADULT")
    }
}

impl From<MangaDto> for Manga {
    fn from(value: MangaDto) -> Self {
        let title = truncate_field("manga title", value.title, limit::MANGA_TEXT);
        let alt_title = value
            .alt_title
            .map(|val| truncate_field("manga alt_title", val, limit::MANGA_TEXT));
        let url = truncate_field("manga url", value.url, limit::MANGA_TEXT);
        let public_url = truncate_field("manga public_url", value.public_url, limit::MANGA_TEXT);
        let cover_url = truncate_field("manga cover_url", value.cover_url, limit::MANGA_TEXT);
        let large_cover_url = value
            .large_cover_url
            .map(|val| truncate_field("manga large_cover_url", val, limit::MANGA_TEXT));
        let author = value
            .author
            .map(|val| truncate_field("manga author", val, limit::MANGA_AUTHOR));
        let source = truncate_field("manga source", value.source, limit::MANGA_SOURCE);
        // Single place that derives `content_rating` from `nsfw` when a client
        // only sent the boolean (legacy Kotatsu clients). Both DB
        // columns are stored independently, so writes normalize the pair here.
        let content_rating = value
            .content_rating
            .or_else(|| value.nsfw.then_some("ADULT".to_string()))
            .map(|val| truncate_field("manga content_rating", val, limit::MANGA_CONTENT_RATING));

        Manga {
            id: value.id,
            title,
            alt_title,
            url,
            public_url,
            rating: value.rating,
            nsfw: value.nsfw,
            content_rating,
            cover_url,
            large_cover_url,
            state: value
                .state
                .map(|val| truncate_field("manga state", val, limit::MANGA_STATE)),
            author,
            source,
        }
    }
}

impl From<Manga> for MangaDto {
    fn from(value: Manga) -> Self {
        MangaDto {
            id: value.id,
            title: value.title,
            alt_title: value.alt_title,
            url: value.url,
            public_url: value.public_url,
            rating: value.rating,
            nsfw: value.nsfw,
            content_rating: value.content_rating,
            cover_url: value.cover_url,
            large_cover_url: value.large_cover_url,
            state: value.state,
            author: value.author,
            source: value.source,
        }
    }
}

pub struct MangaResourceOutput {
    pub manga: MangaDto,
    pub tags: Vec<MangaTagDto>,
}

pub struct ListMangaResourceOutput {
    pub manga: Vec<MangaDto>,
    pub manga_tags: Vec<MangaTagDto>,
}

pub struct ListMangaQuery {
    pub limit: i64,
    pub offset: i64,
}

impl From<ListMangaQuery> for MangaPagination {
    fn from(value: ListMangaQuery) -> Self {
        MangaPagination {
            limit: value.limit,
            offset: value.offset,
        }
    }
}
