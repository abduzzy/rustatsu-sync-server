use std::sync::Arc;

use rustatsu_core::{
    application::{
        backup::port::BackupService,
        favourite::port::FavouriteSyncService,
        history::port::HistorySyncService,
        library::port::LibraryService,
        manga::port::MangaQueryService,
        user::port::{AuthService, PasswordResetService, UserQueryService},
    },
    bootstrap::App,
    config::Config,
};
use sqlx::PgPool;
use tokio_util::task::TaskTracker;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Config,
    pub background_tasks: TaskTracker,

    pub manga_query_service: Arc<dyn MangaQueryService>,
    pub auth_service: Arc<dyn AuthService>,
    pub password_reset_service: Arc<dyn PasswordResetService>,
    pub user_query_service: Arc<dyn UserQueryService>,
    pub favourite_sync_service: Arc<dyn FavouriteSyncService>,
    pub history_sync_service: Arc<dyn HistorySyncService>,
    pub library_service: Arc<dyn LibraryService>,
    pub backup_service: Arc<dyn BackupService>,
}

pub type SharedAppState = Arc<AppState>;

impl AppState {
    pub fn from_app(app: App) -> Self {
        let services = app.services;

        AppState {
            pool: app.pool,
            config: app.config,
            background_tasks: app.background_tasks,
            manga_query_service: services.manga_query_service.clone(),
            auth_service: services.auth_service.clone(),
            password_reset_service: services.password_reset_service.clone(),
            user_query_service: services.user_query_service.clone(),
            favourite_sync_service: services.favourite_sync_service.clone(),
            history_sync_service: services.history_sync_service.clone(),
            library_service: services.library_service.clone(),
            backup_service: services.backup_service.clone(),
        }
    }
}
