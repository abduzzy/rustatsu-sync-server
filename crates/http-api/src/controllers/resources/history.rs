use std::sync::Arc;

use axum::{
    Extension, Json,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};

use crate::{
    dto::{
        request::UserHistoryRequest, response::UserHistoryResponse,
        unknown_fields::WithUnknownFields,
    },
    error::Error,
    model::User,
    state::SharedAppState,
};

#[tracing::instrument(name = "request::list_user_history", skip_all)]
pub async fn index(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
) -> Result<Json<UserHistoryResponse>, Error> {
    let history_resource = app_state.history_sync_service.get(user.id).await?;

    Ok(Json(history_resource.into()))
}

#[tracing::instrument(name = "request::update_user_history", skip_all)]
pub async fn store(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
    headers: HeaderMap,
    Json(upload): Json<WithUnknownFields<UserHistoryRequest>>,
) -> Result<impl IntoResponse, Error> {
    let user_history = upload.report(&headers);
    let request = user_history.clone();
    app_state
        .history_sync_service
        .insert(user.id, user_history.into())
        .await?;

    let history_resource = app_state.history_sync_service.get(user.id).await?;
    let response: UserHistoryResponse = history_resource.into();

    if response.content_equals(&request) {
        return Ok(StatusCode::NO_CONTENT.into_response());
    }

    Ok(Json(response).into_response())
}
