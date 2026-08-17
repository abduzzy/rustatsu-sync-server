pub mod fake;

use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{
        Request, Response, StatusCode,
        header::{AUTHORIZATION, CONTENT_TYPE},
    },
};
use http_body_util::BodyExt;
use rustatsu_core::{application::user::model::UserInput, config::Config};
use rustatsu_http_api::{model::User, routes::init_router, state::AppState};
use sqlx::{Executor, PgPool, postgres::PgPoolOptions};
use std::net::SocketAddr;
use tower::ServiceExt;
use uuid::Uuid;

// Reset-token internals no longer leak through `UserDto`; tests read the
// columns directly instead.
#[allow(dead_code)]
pub async fn reset_token_hash(pool: &PgPool, user_id: i64) -> Option<String> {
    sqlx::query_scalar::<_, Option<String>>(
        "SELECT password_reset_token_hash FROM users WHERE id = $1;",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .expect("failed to read password_reset_token_hash")
}

#[allow(dead_code)]
pub async fn reset_token_expires_at(pool: &PgPool, user_id: i64) -> Option<i64> {
    sqlx::query_scalar::<_, Option<i64>>(
        "SELECT password_reset_token_expires_at FROM users WHERE id = $1;",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .expect("failed to read password_reset_token_expires_at")
}

pub struct TestState {
    pub app_state: AppState,
    pub enable_database: bool,
}

impl TestState {
    pub fn create_config() -> Config {
        let _ = dotenvy::dotenv();
        if std::env::var("JWT__SECRET").is_err() {
            unsafe {
                std::env::set_var("JWT__SECRET", "test-jwt-secret-that-is-long-enough");
            }
        }
        if std::env::var("APPLICATION__HMAC_SECRET").is_err() {
            unsafe {
                std::env::set_var(
                    "APPLICATION__HMAC_SECRET",
                    "test-hmac-secret-that-is-long-enough",
                );
            }
        }
        Config::new().expect("Failed to load configuration")
    }

    pub async fn new(enable_db: bool) -> Self {
        let config = Self::create_config();

        Self::new_with_config(enable_db, config).await
    }

    pub async fn new_with_config(enable_db: bool, mut config: Config) -> Self {
        let uuid = Uuid::new_v4().to_string().replace("-", "");
        config.application.run_migration = false;
        config.database.database_name = format!("rustatsu_test_{}", uuid);

        if enable_db {
            let without_db_pool = PgPoolOptions::new()
                .min_connections(1)
                .max_connections(1)
                .connect_with(config.database.without_db())
                .await
                .expect("unable to connect database");

            without_db_pool
                .execute(sqlx::AssertSqlSafe(format!(
                    "CREATE DATABASE {};",
                    config.database.database_name
                )))
                .await
                .expect("failed create database");

            drop(without_db_pool);
        }

        let app = rustatsu_core::bootstrap::build(config.clone())
            .await
            .expect("failed to build application");
        let app_state = AppState::from_app(app);
        if enable_db {
            sqlx::migrate!("../../migrations")
                .run(&app_state.pool)
                .await
                .expect("undo migrations");
        }

        TestState {
            app_state,
            enable_database: enable_db,
        }
    }

    pub async fn generate_jwt_with_user(&self) -> (User, String) {
        let (user_dto, token) = self
            .app_state
            .auth_service
            .login_or_create(UserInput {
                email: "test@email.com".to_string(),
                password: "password".into(),
                nickname: None,
            })
            .await
            .expect("failed generating user");

        (user_dto.into(), token)
    }

    pub async fn generate_response(&self, request: Request<Body>) -> Response<Body> {
        let app = init_router(self.app_state.clone());

        // The rate-limit middleware extracts ConnectInfo; oneshot
        // requests must carry the extension themselves.
        let mut request = request;
        request
            .extensions_mut()
            .insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 8080))));

        app.oneshot(request).await.unwrap()
    }

    #[allow(dead_code)]
    pub async fn post_json(
        &self,
        uri: &str,
        token: Option<&str>,
        body: &serde_json::Value,
    ) -> (StatusCode, String) {
        let mut request = Request::builder()
            .method("POST")
            .uri(uri)
            .header(CONTENT_TYPE, "application/json");
        if let Some(token) = token {
            request = request.header(AUTHORIZATION, format!("Bearer {token}"));
        }

        let response = self
            .generate_response(request.body(Body::from(body.to_string())).unwrap())
            .await;
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();

        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    pub async fn cleanup(&mut self) {
        self.app_state.pool.close().await;

        let without_db_pool = PgPoolOptions::new()
            .min_connections(1)
            .max_connections(1)
            .connect_with(self.app_state.config.database.without_db())
            .await
            .expect("unable to connect database");
        let _ = without_db_pool
            .execute(sqlx::AssertSqlSafe(format!(
                "DROP DATABASE IF EXISTS {} WITH (FORCE)",
                self.app_state.config.database.database_name,
            )))
            .await
            .expect("Unable drop database");

        self.enable_database = false;
    }
}

impl Drop for TestState {
    fn drop(&mut self) {
        assert!(
            !self.enable_database,
            "Database not dropped. Call `app_test_state.cleanup()`"
        );
    }
}
