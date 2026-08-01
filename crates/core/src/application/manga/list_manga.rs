use std::sync::Arc;

use crate::application::{
    error::ApplicationError,
    manga::model::{ListMangaQuery, ListMangaResourceOutput, MangaDto},
    tag::model::fetch_manga_tags,
};
use crate::domain::{manga::port::MangaRepository, tag::port::TagRepository};
use tracing::{Level, info, instrument};

pub struct ListMangaUseCase {
    pub manga_repository: Arc<dyn MangaRepository>,
    pub tag_repository: Arc<dyn TagRepository>,
}

impl ListMangaUseCase {
    #[instrument(name = "usecase::list_manga", skip_all, fields(limit = %query.limit, offset = %query.offset), level = Level::DEBUG, err(level = Level::ERROR))]
    pub async fn execute(
        &self,
        query: ListMangaQuery,
    ) -> Result<ListMangaResourceOutput, ApplicationError> {
        let manga: Vec<MangaDto> = self
            .manga_repository
            .list_with_pagination(query.into())
            .await?
            .into_iter()
            .map(Into::into)
            .collect();

        if manga.is_empty() {
            // An empty library is a normal case, not a warning.
            info!("manga list is empty");

            return Ok(ListMangaResourceOutput {
                manga,
                manga_tags: Vec::new(),
            });
        }

        let manga_ids: Vec<i64> = manga.iter().map(|manga| manga.id).collect();

        let manga_tags = fetch_manga_tags(&self.tag_repository, &manga_ids).await?;

        Ok(ListMangaResourceOutput { manga, manga_tags })
    }
}
