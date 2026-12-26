use axum::{http::StatusCode, response::IntoResponse};
use rustatsu_core::{application::error::ApplicationError, domain::error::DomainError};
use validator::ValidationErrors;

#[derive(thiserror::Error)]
pub enum Error {
    #[error("error from jwt: {0}")]
    JwtError(
        #[source]
        #[from]
        jsonwebtoken::errors::Error,
    ),

    #[error("Validation error: {0}")]
    Validation(
        #[source]
        #[from]
        ValidationErrors,
    ),

    #[error("unexpected error: {0}")]
    UnexpectedError(#[source] anyhow::Error),

    #[error("application error: {0}")]
    ApplicationError(
        #[source]
        #[from]
        ApplicationError,
    ),

    #[error("{0} not found")]
    ResourceNotFound(String),

    #[error("unauthorized")]
    Unauthorized,
}

impl Error {
    fn status_code(&self) -> StatusCode {
        match self {
            Error::Validation(_) => StatusCode::BAD_REQUEST,
            Error::ApplicationError(application_error) => match application_error {
                ApplicationError::DomainError(domain_error) => match domain_error {
                    DomainError::DatabaseError(_)
                    | DomainError::PasswordManagerError(_)
                    | DomainError::HashTokenError(_)
                    | DomainError::Other(_) => StatusCode::INTERNAL_SERVER_ERROR,
                    DomainError::PasswordNotMatch | DomainError::AuthTokenError(_) => {
                        StatusCode::UNAUTHORIZED
                    }
                    // A unique-constraint violation (e.g. duplicate email on
                    // registration) surfaces as a typed domain error -> 409.
                    DomainError::Conflict(_) => StatusCode::CONFLICT,
                    DomainError::InvalidBackup(_) => StatusCode::BAD_REQUEST,
                },
                ApplicationError::RegisterIsForbidden | ApplicationError::Unauthorized => {
                    StatusCode::UNAUTHORIZED
                }
                // Not 401: the web app would take that as signed out.
                ApplicationError::WrongCurrentPassword => StatusCode::BAD_REQUEST,
                ApplicationError::ResourceNotFound(_) => StatusCode::NOT_FOUND,
            },
            Error::ResourceNotFound(_) => StatusCode::NOT_FOUND,
            Error::Unauthorized => StatusCode::UNAUTHORIZED,
            // An invalid/expired JWT is a client-auth failure -> 401.
            Error::JwtError(_) => StatusCode::UNAUTHORIZED,
            Error::UnexpectedError(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Text shown to people: the app displays the body of a failed login or
    /// password reset as is. Never include internal details.
    fn public_message(&self) -> String {
        match self {
            Error::Validation(errors) => errors.to_string(),
            Error::ResourceNotFound(name) => format!("{name} not found"),
            Error::ApplicationError(ApplicationError::ResourceNotFound(message))
            | Error::ApplicationError(ApplicationError::DomainError(
                DomainError::Conflict(message) | DomainError::InvalidBackup(message),
            )) => message.clone(),
            Error::ApplicationError(ApplicationError::WrongCurrentPassword) => {
                "The current password is wrong".to_string()
            }
            // The same text for both, so it doesn't reveal which emails exist.
            Error::ApplicationError(
                ApplicationError::RegisterIsForbidden
                | ApplicationError::DomainError(DomainError::PasswordNotMatch),
            ) => "Wrong email or password".to_string(),
            _ if self.status_code() == StatusCode::UNAUTHORIZED => {
                "Please sign in again".to_string()
            }
            _ => "Something went wrong on the server".to_string(),
        }
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        // Client errors (4xx) are expected and logged at warn; only real
        // server failures (5xx) are logged at error.
        match self.status_code().as_u16() {
            400..=499 => tracing::warn!("request failed: {:?}", self),
            _ => tracing::error!("error: {:?}", self),
        }

        (self.status_code(), self.public_message()).into_response()
    }
}

impl std::fmt::Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        error_chain_fmt(self, f)
    }
}

pub fn error_chain_fmt(
    e: &impl std::error::Error,
    f: &mut std::fmt::Formatter<'_>,
) -> std::fmt::Result {
    writeln!(f, "{}\n", e)?;
    let mut current = e.source();
    while let Some(cause) = current {
        writeln!(f, "Caused by:\n\t{}", cause)?;
        current = cause.source();
    }

    Ok(())
}
