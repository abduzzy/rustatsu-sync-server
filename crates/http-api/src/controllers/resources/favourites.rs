use std::sync::Arc;

use axum::{Extension, Json, extract::State, http::StatusCode, response::IntoResponse};

use crate::{
    dto::{request::UserFavouriteRequest, response::UserFavouriteResponse},
    error::Error,
    model::User,
    state::SharedAppState,
};

#[tracing::instrument(name = "request::list_user_favourite", skip_all)]
pub async fn index(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
) -> Result<Json<UserFavouriteResponse>, Error> {
    let user_favourite_resource = app_state.favourite_sync_service.get(user.id).await?;

    Ok(Json(user_favourite_resource.into()))
}

#[tracing::instrument(name = "request::update_user_favourite", skip_all)]
pub async fn store(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
    Json(user_favourite): Json<UserFavouriteRequest>,
) -> Result<impl IntoResponse, Error> {
    let request = user_favourite.clone();
    app_state
        .favourite_sync_service
        .insert(user.id, user_favourite.into())
        .await?;

    let user_favourite_resource = app_state.favourite_sync_service.get(user.id).await?;
    let response: UserFavouriteResponse = user_favourite_resource.into();

    if response.content_equals(&request) {
        return Ok(StatusCode::NO_CONTENT.into_response());
    }

    Ok(Json(response).into_response())
}
