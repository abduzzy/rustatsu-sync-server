use std::{collections::HashSet, sync::Arc};

use anyhow::Context;
use async_trait::async_trait;
use chrono::Utc;
use tokio::sync::{Semaphore, SemaphorePermit};
use tracing::{Level, instrument};

use crate::application::{
    backup::{
        merge::{Stored, merge},
        model::{ExportedBackup, ImportSummary},
        port::BackupService,
    },
    error::ApplicationError,
};
use crate::domain::{
    backup::{
        model::{BackupData, ImportChanges},
        port::{BackupFile, BackupRepository},
    },
    category::port::CategoryRepository,
    error::DomainError,
    favourite::port::FavouriteRepository,
    history::port::HistoryRepository,
    manga::port::MangaRepository,
    tag::port::TagRepository,
};

/// A backup can take a few hundred MB of memory while it is handled.
const MAX_CONCURRENT_BACKUPS: usize = 2;

pub struct BackupServiceImpl {
    pub backup_file: Arc<dyn BackupFile>,
    pub backup_repository: Arc<dyn BackupRepository>,
    pub history_repository: Arc<dyn HistoryRepository>,
    pub category_repository: Arc<dyn CategoryRepository>,
    pub favourite_repository: Arc<dyn FavouriteRepository>,
    pub manga_repository: Arc<dyn MangaRepository>,
    pub tag_repository: Arc<dyn TagRepository>,
    pub slots: Semaphore,
}

impl BackupServiceImpl {
    pub fn new_slots() -> Semaphore {
        Semaphore::new(MAX_CONCURRENT_BACKUPS)
    }

    async fn slot(&self) -> Result<SemaphorePermit<'_>, DomainError> {
        Ok(self.slots.acquire().await.context("backups are closed")?)
    }

    async fn stored(&self, user_id: i64) -> Result<Stored, DomainError> {
        Ok(Stored {
            history: self.history_repository.list_by_user_id(user_id).await?,
            categories: self.category_repository.list_by_user_id(user_id).await?,
            favourites: self.favourite_repository.list_by_user_id(user_id).await?,
        })
    }

    async fn plan(
        &self,
        user_id: i64,
        file: Vec<u8>,
    ) -> Result<(ImportChanges, ImportSummary), ApplicationError> {
        let backup_file = self.backup_file.clone();
        let backup = blocking(move || backup_file.decode(user_id, &file)).await?;

        merge(user_id, &self.stored(user_id).await?, backup)
    }
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, DomainError> + Send + 'static,
) -> Result<T, DomainError> {
    tokio::task::spawn_blocking(work)
        .await
        .context("backup task failed")?
}

#[async_trait]
impl BackupService for BackupServiceImpl {
    #[instrument(name = "usecase::export_backup", skip_all, fields(user_id = %user_id), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn export(&self, user_id: i64) -> Result<ExportedBackup, ApplicationError> {
        let _slot = self.slot().await?;

        let created_at = Utc::now().timestamp_millis();
        let Stored {
            mut history,
            mut categories,
            mut favourites,
        } = self.stored(user_id).await?;
        history.retain(|item| item.deleted_at == 0);
        categories.retain(|item| item.deleted_at == 0);
        // The app can't show favourites of a deleted category.
        let live: HashSet<i64> = categories.iter().map(|item| item.id).collect();
        favourites.retain(|item| item.deleted_at == 0 && live.contains(&item.category_id));

        let manga_ids: Vec<i64> = history
            .iter()
            .map(|item| item.manga_id)
            .chain(favourites.iter().map(|item| item.manga_id))
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        let data = BackupData {
            created_at: Some(created_at),
            manga: self.manga_repository.list_by_ids(&manga_ids).await?,
            manga_tags: self.tag_repository.list_by_manga_ids(&manga_ids).await?,
            history,
            categories,
            favourites,
            skipped_sections: Vec::new(),
        };

        let backup_file = self.backup_file.clone();
        let file = blocking(move || backup_file.encode(data)).await?;

        Ok(ExportedBackup { file, created_at })
    }

    #[instrument(name = "usecase::preview_backup", skip_all, fields(user_id = %user_id), level = Level::DEBUG)]
    async fn preview(
        &self,
        user_id: i64,
        file: Vec<u8>,
    ) -> Result<ImportSummary, ApplicationError> {
        let _slot = self.slot().await?;

        Ok(self.plan(user_id, file).await?.1)
    }

    #[instrument(name = "usecase::import_backup", skip_all, fields(user_id = %user_id), level = Level::DEBUG)]
    async fn import(&self, user_id: i64, file: Vec<u8>) -> Result<ImportSummary, ApplicationError> {
        let _slot = self.slot().await?;

        let (changes, summary) = self.plan(user_id, file).await?;
        self.backup_repository
            .import(changes, Utc::now().timestamp_millis())
            .await?;

        Ok(summary)
    }
}
