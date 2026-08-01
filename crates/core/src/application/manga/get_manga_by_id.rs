use std::sync::Arc;

use crate::application::{
    error::ApplicationError,
    manga::model::{MangaDto, MangaResourceOutput},
    tag::model::fetch_manga_tags,
};
use crate::domain::{manga::port::MangaRepository, tag::port::TagRepository};
use tracing::{Level, instrument};

pub struct GetMangaByIdUseCase {
    pub manga_repository: Arc<dyn MangaRepository>,
    pub tag_repository: Arc<dyn TagRepository>,
}

impl GetMangaByIdUseCase {
    #[instrument(name = "usecase::get_manga_by_id", skip_all, fields(manga_id = %manga_id), level = Level::DEBUG, err(level = Level::ERROR))]
    pub async fn execute(
        &self,
        manga_id: i64,
    ) -> Result<Option<MangaResourceOutput>, ApplicationError> {
        let manga: MangaDto = match self.manga_repository.get_by_id(manga_id).await? {
            Some(manga) => manga.into(),
            None => return Ok(None),
        };

        let tags = fetch_manga_tags(&self.tag_repository, &[manga_id]).await?;

        Ok(Some(MangaResourceOutput { manga, tags }))
    }
}
