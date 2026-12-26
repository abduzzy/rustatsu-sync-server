use crate::domain::error::DomainError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApplicationError {
    #[error("domain error: {0}")]
    DomainError(
        #[source]
        #[from]
        DomainError,
    ),

    #[error("register is forbidden")]
    RegisterIsForbidden,

    #[error("resource is missing: {0}")]
    ResourceNotFound(String),

    #[error("the current password is wrong")]
    WrongCurrentPassword,

    #[error("unauthorized")]
    Unauthorized,
}
