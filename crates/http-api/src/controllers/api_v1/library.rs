use std::sync::Arc;

use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};

use crate::{
    dto::api_v1::{FavouriteList, HistoryList},
    error::Error,
    model::User,
    state::SharedAppState,
};

#[tracing::instrument(name = "request::list_library_history", skip_all)]
pub async fn history(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
) -> Result<Json<HistoryList>, Error> {
    Ok(Json(
        app_state.library_service.history(user.id).await?.into(),
    ))
}

#[tracing::instrument(name = "request::list_library_favourites", skip_all)]
pub async fn favourites(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
) -> Result<Json<FavouriteList>, Error> {
    Ok(Json(
        app_state.library_service.favourites(user.id).await?.into(),
    ))
}

#[tracing::instrument(name = "request::remove_history", skip_all, fields(manga_id = %manga_id))]
pub async fn remove_history(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
    Path(manga_id): Path<i64>,
) -> Result<StatusCode, Error> {
    app_state
        .library_service
        .remove_history(user.id, manga_id)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

#[tracing::instrument(name = "request::remove_favourite", skip_all, fields(category_id = %category_id, manga_id = %manga_id))]
pub async fn remove_favourite(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
    Path((category_id, manga_id)): Path<(i64, i64)>,
) -> Result<StatusCode, Error> {
    app_state
        .library_service
        .remove_favourite(user.id, category_id, manga_id)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}
