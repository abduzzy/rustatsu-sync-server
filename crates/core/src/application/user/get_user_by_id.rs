use std::sync::Arc;

use crate::application::{
    error::ApplicationError,
    user::{model::UserDto, port::UserQueryService},
};
use crate::domain::user::port::UserRepository;
use async_trait::async_trait;
use tracing::{Level, instrument};

pub struct GetUserByIdUseCase {
    pub user_repository: Arc<dyn UserRepository>,
}

impl GetUserByIdUseCase {
    #[instrument(name = "usecase::get_user_by_id", skip_all, fields(user_id = %user_id), level = Level::DEBUG, err(level = Level::ERROR))]
    pub async fn execute(&self, user_id: i64) -> Result<Option<UserDto>, ApplicationError> {
        let user: Option<UserDto> = self
            .user_repository
            .get_by_id(user_id)
            .await?
            .map(|val| val.into());

        Ok(user)
    }
}

#[async_trait]
impl UserQueryService for GetUserByIdUseCase {
    async fn get_by_id(&self, user_id: i64) -> Result<Option<UserDto>, ApplicationError> {
        self.execute(user_id).await
    }
}
