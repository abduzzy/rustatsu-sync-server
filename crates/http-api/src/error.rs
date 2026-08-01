use axum::{http::StatusCode, response::IntoResponse};
use rustatsu_core::application::error::ApplicationError;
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
                    rustatsu_core::domain::error::DomainError::DatabaseError(_)
                    | rustatsu_core::domain::error::DomainError::PasswordManagerError(_)
                    | rustatsu_core::domain::error::DomainError::HashTokenError(_)
                    | rustatsu_core::domain::error::DomainError::Other(_) => {
                        StatusCode::INTERNAL_SERVER_ERROR
                    }
                    rustatsu_core::domain::error::DomainError::PasswordNotMatch
                    | rustatsu_core::domain::error::DomainError::AuthTokenError(_) => {
                        StatusCode::UNAUTHORIZED
                    }
                    // A unique-constraint violation (e.g. duplicate email on
                    // registration) surfaces as a typed domain error -> 409.
                    rustatsu_core::domain::error::DomainError::Conflict(_) => StatusCode::CONFLICT,
                },
                ApplicationError::RegisterIsForbidden | ApplicationError::Unauthorized => {
                    StatusCode::UNAUTHORIZED
                }
                ApplicationError::ResourceNotFound(_) => StatusCode::NOT_FOUND,
            },
            Error::ResourceNotFound(_) => StatusCode::NOT_FOUND,
            Error::Unauthorized => StatusCode::UNAUTHORIZED,
            // An invalid/expired JWT is a client-auth failure -> 401.
            Error::JwtError(_) => StatusCode::UNAUTHORIZED,
            Error::UnexpectedError(_) => StatusCode::INTERNAL_SERVER_ERROR,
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

        match self {
            Error::Validation(validation_error) => {
                (StatusCode::BAD_REQUEST, validation_error.to_string()).into_response()
            }
            Error::ApplicationError(application_error) => match application_error {
                ApplicationError::DomainError(domain_error) => match domain_error {
                    rustatsu_core::domain::error::DomainError::DatabaseError(_) => {
                        StatusCode::INTERNAL_SERVER_ERROR.into_response()
                    }
                    rustatsu_core::domain::error::DomainError::PasswordManagerError(_) => {
                        StatusCode::INTERNAL_SERVER_ERROR.into_response()
                    }
                    rustatsu_core::domain::error::DomainError::PasswordNotMatch => {
                        StatusCode::UNAUTHORIZED.into_response()
                    }
                    rustatsu_core::domain::error::DomainError::HashTokenError(_) => {
                        StatusCode::INTERNAL_SERVER_ERROR.into_response()
                    }
                    rustatsu_core::domain::error::DomainError::Other(_) => {
                        StatusCode::INTERNAL_SERVER_ERROR.into_response()
                    }
                    // Client-provided tokens that fail to decode are an auth
                    // failure, not a server error.
                    rustatsu_core::domain::error::DomainError::AuthTokenError(_) => {
                        StatusCode::UNAUTHORIZED.into_response()
                    }
                    // A unique-constraint violation (e.g. duplicate email on
                    // registration) surfaces as a typed domain error -> 409.
                    rustatsu_core::domain::error::DomainError::Conflict(message) => {
                        (StatusCode::CONFLICT, message).into_response()
                    }
                },
                ApplicationError::RegisterIsForbidden => StatusCode::UNAUTHORIZED.into_response(),
                ApplicationError::ResourceNotFound(message) => {
                    (StatusCode::NOT_FOUND, message).into_response()
                }
                ApplicationError::Unauthorized => StatusCode::UNAUTHORIZED.into_response(),
            },
            Error::ResourceNotFound(message) => {
                (StatusCode::NOT_FOUND, format!("{} not found", message)).into_response()
            }
            Error::Unauthorized => StatusCode::UNAUTHORIZED.into_response(),
            // An invalid/expired JWT is a client-auth failure -> 401.
            Error::JwtError(_) => StatusCode::UNAUTHORIZED.into_response(),
            Error::UnexpectedError(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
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
