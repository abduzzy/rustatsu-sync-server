use std::borrow::Cow;

use axum::{extract::State, http::StatusCode, response::IntoResponse};
use rustatsu_core::application::user::model::UserResetPasswordInput;
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use validator::{ValidateLength, ValidationError, ValidationErrors};

use crate::{dto::body::JsonBody, error::Error, state::SharedAppState};

#[derive(Deserialize)]
pub struct ResetPasswordRequest {
    pub reset_token: SecretString,
    pub password: SecretString,
}

/// The rule for every new password.
pub(crate) fn validate_new_password(password: &SecretString) -> Result<(), ValidationErrors> {
    if password
        .expose_secret()
        .validate_length(Some(8), Some(32), None)
    {
        return Ok(());
    }

    let mut errors = ValidationErrors::new();
    errors.add(
        "password",
        ValidationError::new("password_length")
            .with_message(Cow::from("Password length must be between 8 and 32")),
    );
    Err(errors)
}

// The reset token must never end up in the tracing span.
#[tracing::instrument(name = "request::reset_password", skip_all)]
pub async fn reset_password(
    State(app_state): State<SharedAppState>,
    JsonBody(request): JsonBody<ResetPasswordRequest>,
) -> Result<impl IntoResponse, Error> {
    validate_new_password(&request.password)?;

    app_state
        .password_reset_service
        .reset(UserResetPasswordInput {
            token: request.reset_token,
            password: request.password,
        })
        .await?;

    Ok(StatusCode::OK.into_response())
}
