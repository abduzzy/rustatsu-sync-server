use crate::domain::notification::model::MailEnvelope;
use crate::domain::notification::port::Mailer;
use anyhow::{Context, Result};
use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::MultiPart,
    transport::smtp::authentication::Credentials,
    transport::smtp::client::{Tls, TlsParameters},
};
use std::time::Duration;
use tracing::debug;

const SMTPS_PORT: u16 = 465;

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
        let mut builder = if use_tls {
            let tls_params = TlsParameters::new_rustls(host.clone())
                .context("failed to create TLS parameters")?;

            // Port 465 is encrypted from the first byte; others upgrade.
            let tls = if port == SMTPS_PORT {
                Tls::Wrapper(tls_params)
            } else {
                Tls::Required(tls_params)
            };
            AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&host).tls(tls)
        } else {
            AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&host)
        };

        if !username.is_empty() {
            builder = builder.credentials(Credentials::new(username, password));
        }

        let transport = builder
            .port(port)
            .timeout(Some(Duration::from_secs(30)))
            .build();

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
            .multipart(MultiPart::alternative_plain_html(
                envelope.text_body,
                envelope.html_body,
            ))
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
