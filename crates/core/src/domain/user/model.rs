use secrecy::SecretString;

pub struct User {
    pub id: i64,
    pub email: String,
    pub password: SecretString,
    pub nickname: Option<String>,
    /// Unix epoch milliseconds of the last favourites sync.
    pub favourites_sync_timestamp: Option<i64>,
    /// Unix epoch milliseconds of the last history sync.
    pub history_sync_timestamp: Option<i64>,
    pub password_reset_token_hash: Option<String>,
    /// Unix epoch seconds at which the reset token expires.
    pub password_reset_token_expires_at: Option<i64>,
}

pub struct UserCreate {
    pub email: String,
    pub password: SecretString,
    pub nickname: Option<String>,
}

pub struct UserUpdateSyncTime {
    pub user_id: i64,
    /// Unix epoch milliseconds of the last successful sync.
    pub time: i64,
}

pub struct UserPasswordReset {
    pub user_id: i64,
    pub token: SecretString,
    /// Unix epoch seconds at which the reset token expires.
    pub expires_at: i64,
}

pub struct UserUpdatePassword {
    pub user_id: i64,
    pub password: SecretString,
}
