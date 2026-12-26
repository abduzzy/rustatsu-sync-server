use std::sync::Arc;

use crate::application::{error::ApplicationError, user::mail::ForgotPasswordMail};
use crate::domain::{
    notification::port::Mailer,
    security::port::{TokenGenerator, TokenHasher},
    user::{model::UserPasswordReset, port::UserRepository},
};
use chrono::{Duration, Utc};
use secrecy::SecretString;
use tokio_util::task::TaskTracker;
use tracing::{Level, error, info, instrument};

pub struct RequestResetPasswordUseCase {
    pub user_repository: Arc<dyn UserRepository>,
    pub token_generator: Arc<dyn TokenGenerator>,
    pub token_hasher: Arc<dyn TokenHasher>,
    pub mailer: Arc<dyn Mailer>,
    /// Emails still being sent, so that shutdown can wait for them.
    pub background_tasks: TaskTracker,
}

impl RequestResetPasswordUseCase {
    #[instrument(name = "usecase::request_reset_user_password", skip_all, fields(email = %email), level = Level::DEBUG, err(level = Level::ERROR))]
    pub async fn execute(
        &self,
        email: &str,
        base_url: &str,
    ) -> Result<Option<String>, ApplicationError> {
        // get user by email
        let user = match self.user_repository.get_by_email(email).await? {
            Some(u) => u,
            None => return Ok(None),
        };

        let expires_at = user.password_reset_token_expires_at;
        let send_mail = match expires_at {
            Some(time) => {
                !(user.password_reset_token_hash.is_some() && time > Utc::now().timestamp())
            }
            None => true,
        };

        if send_mail {
            // generate token and expired date
            let token = self.token_generator.generate(32);
            let expires_at = Utc::now() + Duration::minutes(15);

            // hash token
            let hashed_token = self.token_hasher.hash(&token)?;

            // store token and expired date to database
            self.user_repository
                .update_password_reset_token(UserPasswordReset {
                    user_id: user.id,
                    token: SecretString::from(hashed_token.clone()),
                    expires_at: expires_at.timestamp(),
                })
                .await?;

            let mail = ForgotPasswordMail {
                url: format!("{}/deeplink/reset-password?token={}", base_url, token),
            }
            .to_mail_envelope(user.email);

            // Sent in the background so that neither a mail failure nor the time
            // it takes reveals whether the account exists.
            let mailer = self.mailer.clone();
            let user_repository = self.user_repository.clone();
            let user_id = user.id;
            self.background_tasks.spawn(async move {
                let Err(error) = mailer.send(mail).await else {
                    return;
                };
                error!("failed to send forgot-password mail: {error:?}");

                // Drop the undelivered token, or retries would send nothing
                // until it expires.
                if let Err(error) = user_repository
                    .clear_password_reset_token(user_id, &hashed_token)
                    .await
                {
                    error!("failed to clear undelivered reset token: {error:?}");
                }
            });

            return Ok(Some(token));
        }

        // Rate-limit path is expected behaviour, not a warning.
        info!("already sending forgot-password mail");

        Ok(None)
    }
}
