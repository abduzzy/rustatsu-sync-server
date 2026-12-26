use std::sync::Arc;

use axum::{
    Extension, Json,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};

use crate::{
    dto::body::JsonBody,
    dto::{
        request::UserFavouriteRequest, response::UserFavouriteResponse,
        unknown_fields::WithUnknownFields,
    },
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
    headers: HeaderMap,
    JsonBody(upload): JsonBody<WithUnknownFields<UserFavouriteRequest>>,
) -> Result<impl IntoResponse, Error> {
    let user_favourite = upload.report(&headers);
    let request = user_favourite.clone();
    app_state
        .favourite_sync_service
        .insert(user.id, user_favourite.into())
        .await?;

    let user_favourite_resource = app_state.favourite_sync_service.get(user.id).await?;
    let response: UserFavouriteResponse = user_favourite_resource.into();

    let differences = response.differences(&request);
    if differences.is_empty() {
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    tracing::info!("sending the full data back, differences: {differences}");

    Ok(Json(response).into_response())
}
