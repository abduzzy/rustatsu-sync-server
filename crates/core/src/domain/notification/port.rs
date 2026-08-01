use async_trait::async_trait;

use crate::domain::{error::DomainError, notification::model::MailEnvelope};

#[async_trait]
pub trait Mailer: Send + Sync {
    async fn send(&self, envelope: MailEnvelope) -> Result<(), DomainError>;
}
