use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("database error: {0}")]
    DatabaseError(#[source] anyhow::Error),

    /// A row violated a unique constraint (e.g. duplicate email on
    /// registration). Mapped by the persistence adapters from
    /// `sqlx::Error::Database` unique-violation errors.
    #[error("conflict: {0}")]
    Conflict(String),

    /// A backup file that can't be used. The message is shown to the user.
    #[error("invalid backup: {0}")]
    InvalidBackup(String),

    #[error("password error: {0}")]
    PasswordManagerError(#[source] anyhow::Error),

    #[error("password not match")]
    PasswordNotMatch,

    #[error("hash token error: {0}")]
    HashTokenError(#[source] anyhow::Error),

    #[error("auth token error: {0}")]
    AuthTokenError(#[source] anyhow::Error),

    #[error("internal error: {0}")]
    Other(#[from] anyhow::Error),
}
