use async_trait::async_trait;

use crate::domain::{
    error::DomainError,
    user::model::{User, UserCreate, UserPasswordReset, UserUpdatePassword, UserUpdateSyncTime},
};

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn get_by_email(&self, email: &str) -> Result<Option<User>, DomainError>;
    async fn get_by_id(&self, id: i64) -> Result<Option<User>, DomainError>;
    async fn create(&self, data: UserCreate) -> Result<User, DomainError>;
    async fn update_favourite_sync_time(&self, data: UserUpdateSyncTime)
    -> Result<(), DomainError>;
    async fn update_history_sync_time(&self, data: UserUpdateSyncTime) -> Result<(), DomainError>;
    async fn update_password_reset_token(&self, data: UserPasswordReset)
    -> Result<(), DomainError>;
    /// Clears the reset token, unless a different one has been stored since.
    async fn clear_password_reset_token(&self, user_id: i64, hash: &str)
    -> Result<(), DomainError>;
    async fn update_user_password(&self, data: UserUpdatePassword) -> Result<(), DomainError>;
    /// Index-based lookup of a single user by reset-token hash.
    async fn get_by_password_reset_token_hash(
        &self,
        hash: &str,
    ) -> Result<Option<User>, DomainError>;
}
