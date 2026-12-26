use std::sync::Arc;

use crate::application::{error::ApplicationError, user::model::ChangePasswordInput};
use crate::domain::{
    error::DomainError,
    security::port::PasswordManager,
    user::{model::UserUpdatePassword, port::UserRepository},
};
use secrecy::{ExposeSecret, SecretString};
use tracing::{Level, instrument};

pub struct ChangePasswordUseCase {
    pub user_repository: Arc<dyn UserRepository>,
    pub password_manager: Arc<dyn PasswordManager>,
}

impl ChangePasswordUseCase {
    #[instrument(name = "usecase::change_password", skip_all, fields(user_id = %data.user_id), level = Level::DEBUG)]
    pub async fn execute(&self, data: ChangePasswordInput) -> Result<(), ApplicationError> {
        let user = self
            .user_repository
            .get_by_id(data.user_id)
            .await?
            .ok_or(ApplicationError::Unauthorized)?;

        // A login token alone isn't enough: it may come from an unlocked computer.
        self.password_manager
            .verify(
                user.password.expose_secret(),
                data.current_password.expose_secret(),
            )
            .map_err(|error| match error {
                DomainError::PasswordNotMatch => ApplicationError::WrongCurrentPassword,
                other => other.into(),
            })?;

        let hashed_password = self
            .password_manager
            .hash_password(data.new_password.expose_secret())?;
        self.user_repository
            .update_user_password(UserUpdatePassword {
                user_id: user.id,
                password: SecretString::from(hashed_password),
            })
            .await?;

        Ok(())
    }
}
