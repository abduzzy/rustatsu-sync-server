use crate::domain::{error::DomainError, security::model::AuthTokenClaim};

pub trait AuthToken: Send + Sync {
    fn encode(&self, claim: &AuthTokenClaim) -> Result<String, DomainError>;
    fn decode(&self, token: &str) -> Result<AuthTokenClaim, DomainError>;
}

pub trait PasswordManager: Send + Sync {
    fn hash_password(&self, password: &str) -> Result<String, DomainError>;
    fn verify(&self, password_hashed: &str, password: &str) -> Result<(), DomainError>;
}

pub trait TokenGenerator: Send + Sync {
    fn generate(&self, length: usize) -> String;
}

pub trait TokenHasher: Send + Sync {
    fn hash(&self, token: &str) -> Result<String, DomainError>;
    fn verify(&self, token: &str, hashed_token: &str) -> Result<bool, DomainError>;
}
