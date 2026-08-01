use crate::domain::error::DomainError;

/// Maps a `sqlx::Error` into a typed domain error. Unique-constraint
/// violations become `DomainError::Conflict`; everything else stays a
/// `DomainError::DatabaseError`.
pub fn map_sqlx_error(error: sqlx::Error) -> DomainError {
    if let Some(database_error) = error.as_database_error()
        && database_error.is_unique_violation()
    {
        return DomainError::Conflict("resource already exists".to_string());
    }

    DomainError::DatabaseError(error.into())
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::error::Error as StdError;
    use std::fmt;

    use sqlx::error::{DatabaseError, ErrorKind};

    use super::{DomainError, map_sqlx_error};

    #[derive(Debug)]
    struct FakeDatabaseError {
        kind: &'static str,
        message: String,
    }

    impl FakeDatabaseError {
        fn unique_violation() -> Self {
            Self {
                kind: "unique",
                message: "duplicate key value violates unique constraint \"users_email_key\""
                    .to_string(),
            }
        }

        fn other() -> Self {
            Self {
                kind: "other",
                message: "some other database error".to_string(),
            }
        }
    }

    impl StdError for FakeDatabaseError {}

    impl fmt::Display for FakeDatabaseError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}", self.message)
        }
    }

    impl DatabaseError for FakeDatabaseError {
        fn message(&self) -> &str {
            &self.message
        }

        fn code(&self) -> Option<Cow<'_, str>> {
            None
        }

        fn as_error(&self) -> &(dyn StdError + Send + Sync + 'static) {
            self
        }

        fn as_error_mut(&mut self) -> &mut (dyn StdError + Send + Sync + 'static) {
            self
        }

        fn into_error(self: Box<Self>) -> Box<dyn StdError + Send + Sync + 'static> {
            self
        }

        fn kind(&self) -> ErrorKind {
            match self.kind {
                "unique" => ErrorKind::UniqueViolation,
                _ => ErrorKind::Other,
            }
        }
    }

    fn unique_violation_error() -> sqlx::Error {
        sqlx::Error::database(FakeDatabaseError::unique_violation())
    }

    #[test]
    fn unique_violation_maps_to_conflict() {
        let error = map_sqlx_error(unique_violation_error());
        assert!(
            matches!(error, DomainError::Conflict(_)),
            "expected Conflict, got {error:?}"
        );
    }

    #[test]
    fn other_database_errors_stay_as_database_error() {
        let error = map_sqlx_error(sqlx::Error::database(FakeDatabaseError::other()));
        assert!(
            matches!(error, DomainError::DatabaseError(_)),
            "expected DatabaseError, got {error:?}"
        );
    }

    #[test]
    fn non_database_errors_stay_as_database_error() {
        let error = map_sqlx_error(sqlx::Error::RowNotFound);
        assert!(
            matches!(error, DomainError::DatabaseError(_)),
            "expected DatabaseError, got {error:?}"
        );
    }
}
