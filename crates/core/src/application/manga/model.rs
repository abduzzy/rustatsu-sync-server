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

// Strings arriving from clients get truncated to the DB column limits; log
// when that happens so silently truncated sync data is observable.
fn truncate_field(field_name: &str, value: String, max_len: usize) -> String {
    if value.chars().count() > max_len {
        tracing::debug!("truncating manga {field_name} to {max_len} chars");
    }
    value.chars().take(max_len).collect()
}

impl From<MangaDto> for Manga {
    fn from(value: MangaDto) -> Self {
        let title = truncate_field("title", value.title, 1020);
        let alt_title = value
            .alt_title
            .map(|val| truncate_field("alt_title", val, 1020));
        let url = truncate_field("url", value.url, 1020);
        let public_url = truncate_field("public_url", value.public_url, 1020);
        let cover_url = truncate_field("cover_url", value.cover_url, 1020);
        let large_cover_url = value
            .large_cover_url
            .map(|val| truncate_field("large_cover_url", val, 1020));
        let author = value.author.map(|val| truncate_field("author", val, 120));
        let source = truncate_field("source", value.source, 120);
        // Single place that derives `content_rating` from `nsfw` when a client
        // only sent the boolean (legacy Kotatsu clients). Both DB
        // columns are stored independently, so writes normalize the pair here.
        let content_rating = value
            .content_rating
            .or_else(|| value.nsfw.then_some("ADULT".to_string()));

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
            state: value.state,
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
