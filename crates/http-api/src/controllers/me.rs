use std::sync::Arc;

use axum::{Extension, Json, extract::State, http::StatusCode};
use rustatsu_core::application::user::model::ChangePasswordInput;
use secrecy::SecretString;
use serde::Deserialize;

use crate::{
    controllers::reset_password::validate_new_password, dto::body::JsonBody, error::Error,
    model::User, state::SharedAppState,
};

#[tracing::instrument(name = "request::me", skip_all)]
pub async fn index(Extension(user): Extension<Arc<User>>) -> Result<Json<Arc<User>>, Error> {
    Ok(Json(user))
}

#[derive(Deserialize)]
pub struct ChangePasswordRequest {
    current_password: SecretString,
    new_password: SecretString,
}

#[tracing::instrument(name = "request::change_password", skip_all)]
pub async fn change_password(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
    JsonBody(request): JsonBody<ChangePasswordRequest>,
) -> Result<StatusCode, Error> {
    validate_new_password(&request.new_password)?;

    app_state
        .auth_service
        .change_password(ChangePasswordInput {
            user_id: user.id,
            current_password: request.current_password,
            new_password: request.new_password,
        })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}
