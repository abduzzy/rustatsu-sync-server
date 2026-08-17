use std::sync::Arc;

use axum::{
    Extension, Json,
    body::Bytes,
    extract::State,
    http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE},
    response::IntoResponse,
};
use chrono::DateTime;

use crate::{dto::api_v1::ImportResult, error::Error, model::User, state::SharedAppState};

#[tracing::instrument(name = "request::export_backup", skip_all)]
pub async fn export(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
) -> Result<impl IntoResponse, Error> {
    let backup = app_state.backup_service.export(user.id).await?;

    // Named like the app's own backups.
    let time = DateTime::from_timestamp_millis(backup.created_at).unwrap_or_default();
    let disposition = format!(
        "attachment; filename=\"kotatsu_{}.bk.zip\"",
        time.format("%Y%m%d-%H%M")
    );

    Ok((
        [
            (CONTENT_TYPE, "application/zip".to_string()),
            (CONTENT_DISPOSITION, disposition),
            (CACHE_CONTROL, "no-store".to_string()),
        ],
        backup.file,
    ))
}

#[tracing::instrument(name = "request::preview_backup", skip_all)]
pub async fn preview(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
    file: Bytes,
) -> Result<Json<ImportResult>, Error> {
    let summary = app_state
        .backup_service
        .preview(user.id, file.into())
        .await?;

    Ok(Json(summary.into()))
}

#[tracing::instrument(name = "request::import_backup", skip_all)]
pub async fn import(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
    file: Bytes,
) -> Result<Json<ImportResult>, Error> {
    let summary = app_state
        .backup_service
        .import(user.id, file.into())
        .await?;

    Ok(Json(summary.into()))
}
