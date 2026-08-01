use async_trait::async_trait;

use crate::application::{
    error::ApplicationError,
    manga::{
        get_manga_by_id::GetMangaByIdUseCase,
        list_manga::ListMangaUseCase,
        model::{ListMangaQuery, ListMangaResourceOutput, MangaResourceOutput},
    },
};

#[async_trait]
pub trait MangaQueryService: Send + Sync {
    async fn list(
        &self,
        query: ListMangaQuery,
    ) -> Result<ListMangaResourceOutput, ApplicationError>;

    async fn get_by_id(
        &self,
        manga_id: i64,
    ) -> Result<Option<MangaResourceOutput>, ApplicationError>;
}

/// Composite inbound-port implementation: delegates to the concrete usecases.
pub struct MangaQueryServiceImpl {
    pub list_manga_use_case: ListMangaUseCase,
    pub get_manga_by_id_use_case: GetMangaByIdUseCase,
}

#[async_trait]
impl MangaQueryService for MangaQueryServiceImpl {
    async fn list(
        &self,
        query: ListMangaQuery,
    ) -> Result<ListMangaResourceOutput, ApplicationError> {
        self.list_manga_use_case.execute(query).await
    }

    async fn get_by_id(
        &self,
        manga_id: i64,
    ) -> Result<Option<MangaResourceOutput>, ApplicationError> {
        self.get_manga_by_id_use_case.execute(manga_id).await
    }
}
