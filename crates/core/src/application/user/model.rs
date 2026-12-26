use crate::domain::user::model::User;
use secrecy::SecretString;

pub struct UserDto {
    pub id: i64,
    pub email: String,
    pub nickname: Option<String>,
}

impl From<User> for UserDto {
    fn from(value: User) -> Self {
        UserDto {
            id: value.id,
            email: value.email,
            nickname: value.nickname,
        }
    }
}

pub struct UserInput {
    pub email: String,
    pub password: SecretString,
    pub nickname: Option<String>,
}

pub struct UserResetPasswordInput {
    pub token: SecretString,
    pub password: SecretString,
}

pub struct ChangePasswordInput {
    pub user_id: i64,
    pub current_password: SecretString,
    pub new_password: SecretString,
}
