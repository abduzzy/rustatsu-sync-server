use std::time::Duration;

use axum::{extract::State, http::StatusCode};

use crate::state::SharedAppState;

/// Shorter than the timeout of a typical health check.
const DATABASE_TIMEOUT: Duration = Duration::from_secs(2);

/// Says whether the server can reach its database.
pub async fn index(State(app_state): State<SharedAppState>) -> (StatusCode, &'static str) {
    let query = sqlx::query("SELECT 1").execute(&app_state.pool);

    match tokio::time::timeout(DATABASE_TIMEOUT, query).await {
        Ok(Ok(_)) => (StatusCode::OK, "ok"),
        _ => (StatusCode::SERVICE_UNAVAILABLE, "database unavailable"),
    }
}
