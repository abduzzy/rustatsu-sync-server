use crate::application::{
    manga::model::MangaDto, manga_tag::model::MangaTagLinkDto, tag::model::TagDto,
};
use crate::domain::{manga::model::Manga, manga_tag::model::MangaTagLink, tag::model::Tag};

/// Shared conversion of the manga/tag/manga_tag collections that the
/// favourite and history sync flows have in common.
pub fn collect_sync_assets(
    manga: Vec<MangaDto>,
    tags: Vec<TagDto>,
    manga_tags: Vec<MangaTagLinkDto>,
) -> (Vec<Manga>, Vec<Tag>, Vec<MangaTagLink>) {
    (
        manga.into_iter().map(Into::into).collect(),
        tags.into_iter().map(Into::into).collect(),
        manga_tags.into_iter().map(Into::into).collect(),
    )
}
