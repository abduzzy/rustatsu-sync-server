use crate::domain::{
    error::DomainError,
    user::{
        model::{User, UserCreate, UserPasswordReset, UserUpdatePassword, UserUpdateSyncTime},
        port::UserRepository,
    },
};
use async_trait::async_trait;
use secrecy::{ExposeSecret, SecretString};
use sqlx::PgPool;
use tracing::{Level, info, instrument};

use crate::infrastructure::postgres::error::map_sqlx_error;

// `User.password` is a `SecretString`, which sqlx can't decode directly,
// so rows are read into this plain mirror and converted once.
struct UserRow {
    id: i64,
    email: String,
    password: String,
    nickname: Option<String>,
    favourites_sync_timestamp: Option<i64>,
    history_sync_timestamp: Option<i64>,
    password_reset_token_hash: Option<String>,
    password_reset_token_expires_at: Option<i64>,
}

impl From<UserRow> for User {
    fn from(row: UserRow) -> Self {
        User {
            id: row.id,
            email: row.email,
            password: SecretString::from(row.password),
            nickname: row.nickname,
            favourites_sync_timestamp: row.favourites_sync_timestamp,
            history_sync_timestamp: row.history_sync_timestamp,
            password_reset_token_hash: row.password_reset_token_hash,
            password_reset_token_expires_at: row.password_reset_token_expires_at,
        }
    }
}

pub struct PostgreSQLUserRepository {
    pub pool: PgPool,
}

#[async_trait]
impl UserRepository for PostgreSQLUserRepository {
    #[instrument(name = "repository::get_user_by_email", skip(self), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn get_by_email(&self, email: &str) -> Result<Option<User>, DomainError> {
        sqlx::query_as!(
            UserRow,
            r#"
                SELECT 
                    *
                FROM
                    users
                WHERE
                    lower(email) = lower($1)
                -- Accounts that differ only by case may exist from older versions.
                ORDER BY
                    (email = $1) DESC, id
                LIMIT 1;
            "#,
            email
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx_error)
        .map(|row| row.map(Into::into))
    }

    #[instrument(name = "repository::get_user_by_id", skip(self), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn get_by_id(&self, id: i64) -> Result<Option<User>, DomainError> {
        sqlx::query_as!(
            UserRow,
            r#"
                SELECT 
                    *
                FROM
                    users
                WHERE 
                    id = $1;
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx_error)
        .map(|row| row.map(Into::into))
    }

    #[instrument(name = "repository::get_user_by_password_reset_token_hash", skip(self), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn get_by_password_reset_token_hash(
        &self,
        hash: &str,
    ) -> Result<Option<User>, DomainError> {
        sqlx::query_as!(
            UserRow,
            r#"
                SELECT 
                    *
                FROM
                    users
                WHERE 
                    password_reset_token_hash = $1;
            "#,
            hash
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx_error)
        .map(|row| row.map(Into::into))
    }

    #[instrument(name = "repository::create_user", skip_all, level = Level::DEBUG, err(level = Level::ERROR))]
    async fn create(&self, data: UserCreate) -> Result<User, DomainError> {
        info!("inserting user ({}) to database", data.email);

        let user_id = sqlx::query!(
            r#"
                INSERT INTO USERS 
                    (email, password, nickname)
                VALUES 
                    ($1, $2, $3)
                RETURNING id;
            "#,
            data.email,
            data.password.expose_secret(),
            data.nickname
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        Ok(User {
            id: user_id.id,
            email: data.email,
            password: data.password,
            nickname: data.nickname,
            favourites_sync_timestamp: None,
            history_sync_timestamp: None,
            password_reset_token_hash: None,
            password_reset_token_expires_at: None,
        })
    }

    #[instrument(name = "repository::update_user_favourite_sync_time", skip_all, level = Level::DEBUG, err(level = Level::ERROR))]
    async fn update_favourite_sync_time(
        &self,
        data: UserUpdateSyncTime,
    ) -> Result<(), DomainError> {
        info!(
            "update user({}) favourite sync timestamp to {}",
            data.user_id, data.time
        );

        sqlx::query!(
            r#"
                UPDATE users
                SET
                    favourites_sync_timestamp = $1
                WHERE 
                    id = $2;
            "#,
            data.time,
            data.user_id
        )
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        Ok(())
    }

    #[instrument(name = "repository::update_user_history_sync_time", skip_all, level = Level::DEBUG, err(level = Level::ERROR))]
    async fn update_history_sync_time(&self, data: UserUpdateSyncTime) -> Result<(), DomainError> {
        info!(
            "update user({}) history sync timestamp to {}",
            data.user_id, data.time
        );

        sqlx::query!(
            r#"
                UPDATE users
                SET
                    history_sync_timestamp = $1
                WHERE 
                    id = $2;
            "#,
            data.time,
            data.user_id
        )
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        Ok(())
    }

    #[instrument(name = "repository::update_user_password_reset_token", skip_all, level=Level::DEBUG, err(level=Level::ERROR))]
    async fn update_password_reset_token(
        &self,
        data: UserPasswordReset,
    ) -> Result<(), DomainError> {
        sqlx::query!(
            r#"
                UPDATE users
                SET
                    password_reset_token_hash = $1,
                    password_reset_token_expires_at = $2
                WHERE id = $3;
            "#,
            data.token.expose_secret(),
            data.expires_at,
            data.user_id,
        )
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        Ok(())
    }

    #[instrument(name = "repository::clear_password_reset_token", skip_all, level = Level::DEBUG, err(level = Level::ERROR))]
    async fn clear_password_reset_token(
        &self,
        user_id: i64,
        hash: &str,
    ) -> Result<(), DomainError> {
        sqlx::query!(
            r#"
                UPDATE users
                SET
                    password_reset_token_hash = NULL,
                    password_reset_token_expires_at = NULL
                WHERE id = $1 AND password_reset_token_hash = $2;
            "#,
            user_id,
            hash,
        )
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        Ok(())
    }

    #[instrument(name = "repository::update_user_password", skip_all, level = Level::DEBUG, err(level = Level::ERROR))]
    async fn update_user_password(&self, data: UserUpdatePassword) -> Result<(), DomainError> {
        sqlx::query!(
            r#"
                UPDATE users
                SET 
                    password = $1,
                    password_reset_token_hash = NULL,
                    password_reset_token_expires_at = NULL
                WHERE id = $2;
            "#,
            data.password.expose_secret(),
            data.user_id
        )
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        Ok(())
    }
}
