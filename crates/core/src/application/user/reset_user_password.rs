use std::sync::Arc;

use crate::application::{error::ApplicationError, user::model::UserResetPasswordInput};
use crate::domain::{
    security::port::{PasswordManager, TokenHasher},
    user::{model::UserUpdatePassword, port::UserRepository},
};
use chrono::Utc;
use secrecy::{ExposeSecret, SecretString};
use tracing::{Level, instrument};

/// Shown to the user by the app and the web.
const INVALID_LINK: &str = "The reset link is invalid or has expired";

pub struct ResetUserPasswordUseCase {
    pub user_repository: Arc<dyn UserRepository>,
    pub password_manager: Arc<dyn PasswordManager>,
    pub token_hasher: Arc<dyn TokenHasher>,
}

impl ResetUserPasswordUseCase {
    #[instrument(name = "usecase::reset_user_password", skip_all, level = Level::DEBUG, err(level = Level::ERROR))]
    pub async fn execute(&self, data: UserResetPasswordInput) -> Result<(), ApplicationError> {
        // Look up the user by the hashed reset token (indexed column).
        let hashed_token = self.token_hasher.hash(data.token.expose_secret().trim())?;

        let user = self
            .user_repository
            .get_by_password_reset_token_hash(&hashed_token)
            .await?
            .ok_or(ApplicationError::ResourceNotFound(INVALID_LINK.to_string()))?;

        let now = Utc::now().timestamp();
        let is_expired = user
            .password_reset_token_expires_at
            .map(|expires_at| expires_at <= now)
            .unwrap_or(true);
        if is_expired {
            return Err(ApplicationError::ResourceNotFound(INVALID_LINK.to_string()));
        }

        // hash new password
        let hashed_password = self
            .password_manager
            .hash_password(data.password.expose_secret())?;

        // update user password
        self.user_repository
            .update_user_password(UserUpdatePassword {
                user_id: user.id,
                password: SecretString::from(hashed_password),
            })
            .await?;

        Ok(())
    }
}
