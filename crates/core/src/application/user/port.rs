use async_trait::async_trait;

use crate::application::{
    error::ApplicationError,
    user::{
        change_password::ChangePasswordUseCase,
        get_user_by_auth_token::GetUserByAuthTokenUseCase,
        login_or_create_user::LoginOrCreateUserUseCase,
        model::{ChangePasswordInput, UserDto, UserInput, UserResetPasswordInput},
        request_reset_password::RequestResetPasswordUseCase,
        reset_user_password::ResetUserPasswordUseCase,
    },
};

#[async_trait]
pub trait AuthService: Send + Sync {
    async fn login_or_create(&self, data: UserInput)
    -> Result<(UserDto, String), ApplicationError>;

    async fn get_user_by_token(&self, token: &str) -> Result<Option<UserDto>, ApplicationError>;

    async fn change_password(&self, data: ChangePasswordInput) -> Result<(), ApplicationError>;
}

/// Composite inbound-port implementation: delegates to the concrete usecases.
pub struct AuthServiceImpl {
    pub login_or_create_user_use_case: LoginOrCreateUserUseCase,
    pub get_user_by_auth_token_use_case: GetUserByAuthTokenUseCase,
    pub change_password_use_case: ChangePasswordUseCase,
}

#[async_trait]
impl AuthService for AuthServiceImpl {
    async fn login_or_create(
        &self,
        data: UserInput,
    ) -> Result<(UserDto, String), ApplicationError> {
        self.login_or_create_user_use_case.execute(data).await
    }

    async fn get_user_by_token(&self, token: &str) -> Result<Option<UserDto>, ApplicationError> {
        self.get_user_by_auth_token_use_case.execute(token).await
    }

    async fn change_password(&self, data: ChangePasswordInput) -> Result<(), ApplicationError> {
        self.change_password_use_case.execute(data).await
    }
}

#[async_trait]
pub trait UserQueryService: Send + Sync {
    async fn get_by_id(&self, user_id: i64) -> Result<Option<UserDto>, ApplicationError>;
}

#[async_trait]
pub trait PasswordResetService: Send + Sync {
    async fn request_reset(
        &self,
        email: &str,
        base_url: &str,
    ) -> Result<Option<String>, ApplicationError>;

    async fn reset(&self, data: UserResetPasswordInput) -> Result<(), ApplicationError>;
}

/// Composite inbound-port implementation: delegates to the concrete usecases.
pub struct PasswordResetServiceImpl {
    pub request_reset_password_use_case: RequestResetPasswordUseCase,
    pub reset_user_password_use_case: ResetUserPasswordUseCase,
}

#[async_trait]
impl PasswordResetService for PasswordResetServiceImpl {
    async fn request_reset(
        &self,
        email: &str,
        base_url: &str,
    ) -> Result<Option<String>, ApplicationError> {
        self.request_reset_password_use_case
            .execute(email, base_url)
            .await
    }

    async fn reset(&self, data: UserResetPasswordInput) -> Result<(), ApplicationError> {
        self.reset_user_password_use_case.execute(data).await
    }
}
