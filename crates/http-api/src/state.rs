use std::sync::Arc;

use rustatsu_core::{
    application::{
        favourite::port::FavouriteSyncService,
        history::port::HistorySyncService,
        manga::port::MangaQueryService,
        user::port::{AuthService, PasswordResetService, UserQueryService},
    },
    bootstrap::App,
    config::Config,
};
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Config,

    pub manga_query_service: Arc<dyn MangaQueryService>,
    pub auth_service: Arc<dyn AuthService>,
    pub password_reset_service: Arc<dyn PasswordResetService>,
    pub user_query_service: Arc<dyn UserQueryService>,
    pub favourite_sync_service: Arc<dyn FavouriteSyncService>,
    pub history_sync_service: Arc<dyn HistorySyncService>,
}

pub type SharedAppState = Arc<AppState>;

impl AppState {
    pub fn from_app(app: App) -> Self {
        let services = app.services;

        AppState {
            pool: app.pool,
            config: app.config,
            manga_query_service: services.manga_query_service.clone(),
            auth_service: services.auth_service.clone(),
            password_reset_service: services.password_reset_service.clone(),
            user_query_service: services.user_query_service.clone(),
            favourite_sync_service: services.favourite_sync_service.clone(),
            history_sync_service: services.history_sync_service.clone(),
        }
    }
}
