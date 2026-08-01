use crate::domain::notification::model::MailEnvelope;
use crate::domain::notification::port::Mailer;
use anyhow::{Context, Result};
use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::header::ContentType,
    transport::smtp::authentication::Credentials,
    transport::smtp::client::{Tls, TlsParameters},
};
use std::time::Duration;
use tracing::debug;

pub struct SmtpMailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: String,
}

impl SmtpMailer {
    pub(crate) fn new(
        host: String,
        port: u16,
        username: String,
        password: String,
        from: String,
        use_tls: bool,
    ) -> Result<Self> {
        let creds = Credentials::new(username, password);

        let tls_params =
            TlsParameters::new_rustls(host.clone()).context("failed to create TLS parameters")?;

        let transport = if use_tls {
            AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&host)
                .with_context(|| format!("invalid SMTP host: {host}"))?
                .port(port)
                .credentials(creds)
                .tls(Tls::Required(tls_params))
                .timeout(Some(Duration::from_secs(30)))
                .build()
        } else {
            AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&host)
                .port(port)
                .credentials(creds)
                .timeout(Some(Duration::from_secs(30)))
                .build()
        };

        Ok(Self { transport, from })
    }
}

#[async_trait::async_trait]
impl Mailer for SmtpMailer {
    async fn send(&self, envelope: MailEnvelope) -> Result<(), crate::domain::error::DomainError> {
        let email = Message::builder()
            .from(self.from.parse().context("invalid from address")?)
            .to(envelope.to.parse().context("invalid to address")?)
            .subject(envelope.subject)
            .header(ContentType::TEXT_PLAIN)
            .body(envelope.body)
            .context("failed to build email")?;

        debug!("Sending email to {}", envelope.to);
        self.transport
            .send(email)
            .await
            .context("failed to send email")
            .map(|_| ())
            .map_err(crate::domain::error::DomainError::from)
    }
}
