//! Composition root: `Config -> App`. Connects the pool, runs migrations,
//! wires infrastructure adapters into usecases and exposes the composite
//! inbound-port services the HTTP API depends on.

use std::sync::Arc;

use secrecy::ExposeSecret;
use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio_util::task::TaskTracker;
use tracing::{info, warn};

use crate::{
    application::{
        backup::{port::BackupService, service::BackupServiceImpl},
        favourite::{
            get_user_favourite_resource::GetUserFavouriteResourceUseCase,
            insert_user_favourite_resource::InsertUserFavouriteResourceUseCase,
            port::{FavouriteSyncService, FavouriteSyncServiceImpl},
        },
        history::{
            get_user_history_resource::GetUserHistoryResourceUseCase,
            insert_user_history_resource::InsertUserHistoryResourceUseCase,
            port::{HistorySyncService, HistorySyncServiceImpl},
        },
        library::{port::LibraryService, service::LibraryServiceImpl},
        manga::{
            get_manga_by_id::GetMangaByIdUseCase,
            list_manga::ListMangaUseCase,
            port::{MangaQueryService, MangaQueryServiceImpl},
        },
        user::{
            change_password::ChangePasswordUseCase,
            get_user_by_auth_token::GetUserByAuthTokenUseCase,
            get_user_by_id::GetUserByIdUseCase,
            login_or_create_user::LoginOrCreateUserUseCase,
            port::{
                AuthService, AuthServiceImpl, PasswordResetService, PasswordResetServiceImpl,
                UserQueryService,
            },
            request_reset_password::RequestResetPasswordUseCase,
            reset_user_password::ResetUserPasswordUseCase,
        },
    },
    config::{Config, MailerConfig},
    domain::notification::port::Mailer,
    infrastructure::{
        backup::zip_file::ZipBackupFile,
        mail::{LogMailer, SmtpMailer},
        postgres::{
            backup::PostgreSQLBackupRepository,
            category::PostgreSQLCategoryRepository,
            favourite::PostgreSQLFavouriteRepository,
            history::PostgreSQLHistoryRepository,
            library::PostgreSQLLibraryRepository,
            manga::PostgreSQLMangaRepository,
            sync::{PostgreSQLFavouriteSyncRepository, PostgreSQLHistorySyncRepository},
            tag::PostgreSQLTagRepository,
            user::PostgreSQLUserRepository,
        },
        security::{
            argon_password_manager::ArgonPasswordManager,
            hmac_sha256_token_hasher::HmacSha256TokenHasher, jwt_auth_token::JwtAuthToken,
            secure_random_token_generator::SecureRandomTokenGenerator,
        },
    },
};

/// Composite inbound-port services exposed to the HTTP API driving adapter.
pub struct Services {
    pub manga_query_service: Arc<dyn MangaQueryService>,
    pub auth_service: Arc<dyn AuthService>,
    pub password_reset_service: Arc<dyn PasswordResetService>,
    pub user_query_service: Arc<dyn UserQueryService>,
    pub favourite_sync_service: Arc<dyn FavouriteSyncService>,
    pub history_sync_service: Arc<dyn HistorySyncService>,
    pub library_service: Arc<dyn LibraryService>,
    pub backup_service: Arc<dyn BackupService>,
}

/// The composed application handed to the HTTP API driving adapter.
pub struct App {
    pub services: Arc<Services>,
    pub config: Config,
    pub pool: PgPool,
    /// Work that outlives its request. Wait for it before exiting.
    pub background_tasks: TaskTracker,
}

pub async fn build(config: Config) -> Result<App, anyhow::Error> {
    let pool = PgPoolOptions::new()
        .min_connections(5)
        .max_connections(30)
        .connect_lazy_with(config.database.with_db());

    if config.application.run_migration {
        warn!("running database migrations...");
        // Cap the inline startup migration so a wedged DB doesn't hang boot.
        let migrations = sqlx::migrate!("../../migrations");
        match tokio::time::timeout(std::time::Duration::from_secs(60), migrations.run(&pool)).await
        {
            Ok(Ok(())) => info!("successfully running database migrations"),
            Ok(Err(error)) => return Err(error.into()),
            Err(_) => {
                return Err(anyhow::anyhow!("database migrations timed out after 60s"));
            }
        }
    }

    // --- driven adapters ---
    let password_manager = Arc::new(ArgonPasswordManager {});
    let manga_repository = Arc::new(PostgreSQLMangaRepository { pool: pool.clone() });
    let tag_repository = Arc::new(PostgreSQLTagRepository { pool: pool.clone() });
    let user_repository = Arc::new(PostgreSQLUserRepository { pool: pool.clone() });
    let category_repository = Arc::new(PostgreSQLCategoryRepository { pool: pool.clone() });
    let favourite_repository = Arc::new(PostgreSQLFavouriteRepository { pool: pool.clone() });
    let history_repository = Arc::new(PostgreSQLHistoryRepository { pool: pool.clone() });
    let favourite_sync_repository =
        Arc::new(PostgreSQLFavouriteSyncRepository { pool: pool.clone() });
    let history_sync_repository = Arc::new(PostgreSQLHistorySyncRepository { pool: pool.clone() });
    let token_generator = Arc::new(SecureRandomTokenGenerator {});
    let token_hasher = Arc::new(HmacSha256TokenHasher::new(
        config.application.hmac_secret.expose_secret().to_string(),
    ));
    let auth_token = Arc::new(JwtAuthToken {
        secret: config.jwt.secret.expose_secret().into(),
        iss: config.jwt.iss.expose_secret().into(),
        aud: config.jwt.aud.expose_secret().into(),
    });
    let mailer = build_mailer(&config.mailer)?;
    let background_tasks = TaskTracker::new();

    // --- usecases ---
    let get_manga_by_id_use_case = GetMangaByIdUseCase {
        manga_repository: manga_repository.clone(),
        tag_repository: tag_repository.clone(),
    };
    let list_manga_use_case = ListMangaUseCase {
        manga_repository: manga_repository.clone(),
        tag_repository: tag_repository.clone(),
    };

    let insert_user_favourite_resource_use_case = InsertUserFavouriteResourceUseCase {
        favourite_sync_repository: favourite_sync_repository.clone(),
    };
    let get_user_favourite_resource_use_case = GetUserFavouriteResourceUseCase {
        manga_repository: manga_repository.clone(),
        tag_repository: tag_repository.clone(),
        category_repository: category_repository.clone(),
        favourite_repository: favourite_repository.clone(),
        user_repository: user_repository.clone(),
    };

    let insert_user_history_resource_use_case = InsertUserHistoryResourceUseCase {
        history_sync_repository: history_sync_repository.clone(),
    };
    let get_user_history_resource_use_case = GetUserHistoryResourceUseCase {
        manga_repository: manga_repository.clone(),
        tag_repository: tag_repository.clone(),
        history_repository: history_repository.clone(),
        user_repository: user_repository.clone(),
    };

    let get_user_by_id_use_case = GetUserByIdUseCase {
        user_repository: user_repository.clone(),
    };
    let reset_user_password_use_case = ResetUserPasswordUseCase {
        user_repository: user_repository.clone(),
        password_manager: password_manager.clone(),
        token_hasher: token_hasher.clone(),
    };
    let request_reset_password_use_case = RequestResetPasswordUseCase {
        user_repository: user_repository.clone(),
        token_generator,
        token_hasher,
        mailer,
        background_tasks: background_tasks.clone(),
    };
    let get_user_by_auth_token_use_case = GetUserByAuthTokenUseCase {
        user_repository: user_repository.clone(),
        auth_token: auth_token.clone(),
    };
    let change_password_use_case = ChangePasswordUseCase {
        user_repository: user_repository.clone(),
        password_manager: password_manager.clone(),
    };
    let login_or_create_user_use_case = LoginOrCreateUserUseCase {
        user_repository,
        password_manager,
        auth_token,
        allow_to_register: config.application.allow_registration,
    };

    let library_service = LibraryServiceImpl {
        library_repository: Arc::new(PostgreSQLLibraryRepository { pool: pool.clone() }),
        category_repository: category_repository.clone(),
    };
    let backup_service = BackupServiceImpl {
        backup_file: Arc::new(ZipBackupFile::default()),
        backup_repository: Arc::new(PostgreSQLBackupRepository { pool: pool.clone() }),
        history_repository,
        category_repository,
        favourite_repository,
        manga_repository,
        tag_repository,
        slots: BackupServiceImpl::new_slots(),
    };

    // --- composite inbound-port services ---
    let services = Arc::new(Services {
        manga_query_service: Arc::new(MangaQueryServiceImpl {
            list_manga_use_case,
            get_manga_by_id_use_case,
        }),
        auth_service: Arc::new(AuthServiceImpl {
            login_or_create_user_use_case,
            get_user_by_auth_token_use_case,
            change_password_use_case,
        }),
        password_reset_service: Arc::new(PasswordResetServiceImpl {
            request_reset_password_use_case,
            reset_user_password_use_case,
        }),
        user_query_service: Arc::new(get_user_by_id_use_case),
        favourite_sync_service: Arc::new(FavouriteSyncServiceImpl {
            insert_user_favourite_resource_use_case,
            get_user_favourite_resource_use_case,
        }),
        history_sync_service: Arc::new(HistorySyncServiceImpl {
            insert_user_history_resource_use_case,
            get_user_history_resource_use_case,
        }),
        library_service: Arc::new(library_service),
        backup_service: Arc::new(backup_service),
    });

    Ok(App {
        services,
        config,
        pool,
        background_tasks,
    })
}

/// Select mailer provider based on config. `"log"` logs emails; `"smtp"` sends via SMTP.
fn build_mailer(config: &MailerConfig) -> Result<Arc<dyn Mailer>, anyhow::Error> {
    match config.provider.as_str() {
        "smtp" => {
            let mailer = SmtpMailer::new(
                config.host.clone(),
                config.port,
                config.username.clone(),
                config.password.expose_secret().to_string(),
                config.from.clone(),
                config.use_tls,
            )?;
            Ok(Arc::new(mailer))
        }
        _ => Ok(Arc::new(LogMailer {})),
    }
}
