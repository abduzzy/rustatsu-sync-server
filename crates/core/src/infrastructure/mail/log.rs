use crate::domain::{
    error::DomainError,
    notification::{model::MailEnvelope, port::Mailer},
};
use async_trait::async_trait;
use tracing::{Level, info, instrument};

/// The log mailer only logs the recipient and the subject — never the body
/// (the password-reset link lives in the body).
pub struct LogMailer {}

#[async_trait]
impl Mailer for LogMailer {
    #[instrument(name = "notification::send_mail", skip_all, fields(to = %envelope.to), level = Level::DEBUG, err(level = Level::ERROR))]
    async fn send(&self, envelope: MailEnvelope) -> Result<(), DomainError> {
        info!(
            r#"SENDING MAIL
            --------------
            to: {}
            subject: {}"#,
            envelope.to, envelope.subject
        );

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::domain::notification::{model::MailEnvelope, port::Mailer};

    use super::LogMailer;

    #[tokio::test]
    async fn should_be_ok_when_sending_mail() {
        let mailer = LogMailer {};

        let res = mailer
            .send(MailEnvelope {
                to: "test@email.com".to_string(),
                subject: "subject".to_string(),
                text_body: "body".to_string(),
                html_body: "<p>body</p>".to_string(),
            })
            .await;

        assert!(res.is_ok());
    }
}
