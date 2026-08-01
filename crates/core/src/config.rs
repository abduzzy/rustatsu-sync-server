//! Application configuration loading (config crate: config.yaml + env overrides).
//!
//! Secrets are guarded in `Config::new` — empty values are rejected.

use anyhow::{Context as _, bail};
use config::{Config as ConfigProvider, Environment, File, FileFormat};
use secrecy::{ExposeSecret, SecretString};
use serde_aux::field_attributes::deserialize_number_from_string;
use sqlx::postgres::PgConnectOptions;
use std::path::PathBuf;

#[derive(serde::Deserialize, Debug, Clone)]
pub struct Config {
    pub application: ApplicationConfig,
    pub database: DatabaseConfig,
    pub jwt: JwtConfig,
    pub cors: CorsConfig,
    pub mailer: MailerConfig,
}

#[derive(serde::Deserialize, Debug, Clone)]
pub struct ApplicationConfig {
    #[serde(deserialize_with = "deserialize_number_from_string")]
    pub port: u16,
    pub host: String,
    pub allow_registration: bool,
    pub run_migration: bool,
    pub hmac_secret: SecretString,
    pub base_url: String,
}

impl ApplicationConfig {
    pub fn get_address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    pub fn get_base_url(&self) -> String {
        self.base_url.trim_end_matches('/').to_string()
    }
}

#[derive(serde::Deserialize, Debug, Clone)]
pub struct JwtConfig {
    pub secret: SecretString,
    pub iss: SecretString,
    pub aud: SecretString,
}

#[derive(serde::Deserialize, Debug, Clone)]
pub struct DatabaseConfig {
    pub username: String,
    pub password: SecretString,
    pub host: String,
    #[serde(deserialize_with = "deserialize_number_from_string")]
    pub port: u16,
    pub database_name: String,
}

impl DatabaseConfig {
    pub fn without_db(&self) -> PgConnectOptions {
        PgConnectOptions::new()
            .host(&self.host)
            .port(self.port)
            .username(&self.username)
            .password(self.password.expose_secret())
    }

    pub fn with_db(&self) -> PgConnectOptions {
        self.without_db().database(&self.database_name)
    }
}

#[derive(serde::Deserialize, Debug, Clone)]
pub struct CorsConfig {
    pub allowed_origins: Vec<String>,
}

/// Which `Mailer` implementation to wire. `"log"` logs emails instead of
/// delivering them; `"smtp"` sends via SMTP (see `bootstrap::build_mailer`).
#[derive(serde::Deserialize, Debug, Clone)]
pub struct MailerConfig {
    pub provider: String,
    pub host: String,
    #[serde(deserialize_with = "deserialize_number_from_string")]
    pub port: u16,
    pub username: String,
    pub password: SecretString,
    pub from: String,
    pub use_tls: bool,
}

fn config_directory() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../configuration"))
}

impl Config {
    pub fn new() -> Result<Self, anyhow::Error> {
        let _ = dotenvy::dotenv();
        let base_path = config_directory();

        let settings = ConfigProvider::builder()
            .add_source(File::new(
                base_path.join("config.yaml").to_str().unwrap(),
                FileFormat::Yaml,
            ))
            .add_source(Environment::default().separator("__"))
            .build()
            .context("Failed to load configuration")?;

        let config: Config = settings
            .try_deserialize()
            .context("Failed to parse configuration")?;

        config.guard_secrets()?;

        Ok(config)
    }

    fn guard_secrets(&self) -> Result<(), anyhow::Error> {
        let jwt_secret = self.jwt.secret.expose_secret();
        if jwt_secret.is_empty() {
            bail!("jwt.secret must not be empty");
        }

        let hmac_secret = self.application.hmac_secret.expose_secret();
        if hmac_secret.is_empty() {
            bail!("application.hmac_secret must not be empty");
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use secrecy::SecretString;

    fn base_config() -> Config {
        let base_path = config_directory();

        let mut config: Config = ConfigProvider::builder()
            .add_source(File::new(
                base_path.join("config.yaml").to_str().unwrap(),
                FileFormat::Yaml,
            ))
            .build()
            .map_err(anyhow::Error::msg)
            .unwrap()
            .try_deserialize()
            .map_err(anyhow::Error::msg)
            .unwrap();

        config.jwt.secret = SecretString::from("test-jwt-secret-that-is-long-enough".to_string());
        config.application.hmac_secret =
            SecretString::from("test-hmac-secret-that-is-long-enough".to_string());
        config.database.username = "test_user".to_string();
        config.database.password = SecretString::from("test_password".to_string());
        config
    }

    #[test]
    fn accepts_valid_config_in_local() {
        let config = base_config();
        config
            .guard_secrets()
            .expect("valid local config must be accepted");
    }

    #[test]
    fn rejects_known_default_jwt_secret() {
        let mut config = base_config();
        config.jwt.secret = SecretString::from(KNOWN_DEFAULT_JWT_SECRET.to_string());
        let error = config.guard_secrets().unwrap_err();
        assert!(
            format!("{error}").contains("well-known default"),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn rejects_empty_jwt_secret() {
        let mut config = base_config();
        config.jwt.secret = SecretString::from(String::new());
        let error = config.guard_secrets().unwrap_err();
        assert!(
            format!("{error}").contains("must not be empty"),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn rejects_known_default_hmac_secret() {
        let mut config = base_config();
        config.application.hmac_secret = SecretString::from(KNOWN_DEFAULT_HMAC_SECRET.to_string());
        let error = config.guard_secrets().unwrap_err();
        assert!(
            format!("{error}").contains("well-known default"),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn rejects_empty_hmac_secret() {
        let mut config = base_config();
        config.application.hmac_secret = SecretString::from(String::new());
        let error = config.guard_secrets().unwrap_err();
        assert!(
            format!("{error}").contains("must not be empty"),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn loads_all_attributes_from_config_yaml() {
        let base_path = config_directory();

        let config: Config = ConfigProvider::builder()
            .add_source(File::new(
                base_path.join("config.yaml").to_str().unwrap(),
                FileFormat::Yaml,
            ))
            .build()
            .unwrap()
            .try_deserialize()
            .unwrap();

        assert_eq!(config.application.port, 8000);
        assert_eq!(config.application.host, "127.0.0.1");
        assert!(config.application.allow_registration);
        assert!(config.application.run_migration);
        assert_eq!(config.application.hmac_secret.expose_secret(), "");
        assert_eq!(config.application.base_url, "http://127.0.0.1:8000");

        assert_eq!(config.database.username, "");
        assert_eq!(config.database.password.expose_secret(), "");
        assert_eq!(config.database.host, "127.0.0.1");
        assert_eq!(config.database.port, 5432);
        assert_eq!(config.database.database_name, "rustatsu");

        assert_eq!(config.jwt.secret.expose_secret(), "");
        assert_eq!(config.jwt.iss.expose_secret(), "rustatsu");
        assert_eq!(config.jwt.aud.expose_secret(), "rustatsu");

        assert_eq!(config.mailer.provider, "log");
        assert_eq!(config.mailer.host, "");
        assert_eq!(config.mailer.port, 587);
        assert_eq!(config.mailer.username, "");
        assert_eq!(config.mailer.password.expose_secret(), "");
        assert_eq!(config.mailer.from, "");
        assert!(config.mailer.use_tls);

        assert_eq!(
            config.cors.allowed_origins,
            vec!["https://rustatsu.abdusy.dev"]
        );
    }

    #[test]
    fn environment_variables_override_yaml_values() {
        unsafe { std::env::set_var("APPLICATION__PORT", "9000") };

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let base_path = config_directory();
            let config: Config = ConfigProvider::builder()
                .add_source(File::new(
                    base_path.join("config.yaml").to_str().unwrap(),
                    FileFormat::Yaml,
                ))
                .add_source(Environment::default().separator("__"))
                .build()
                .unwrap()
                .try_deserialize()
                .unwrap();

            assert_eq!(config.application.port, 9000);
        }));

        unsafe { std::env::remove_var("APPLICATION__PORT") };

        assert!(result.is_ok(), "environment override assertion failed");
    }

    #[test]
    fn application_config_get_address_returns_host_and_port() {
        let config = base_config();
        assert_eq!(config.application.get_address(), "127.0.0.1:8000");
    }

    #[test]
    fn application_config_get_base_url_trims_trailing_slash() {
        let config = base_config();
        assert_eq!(config.application.get_base_url(), "http://127.0.0.1:8000");

        let mut app = config.application.clone();
        app.base_url = "http://example.com/".to_string();
        assert_eq!(app.get_base_url(), "http://example.com");
    }

    #[test]
    fn database_config_without_db_builds_connect_options_without_database() {
        let config = base_config();
        let opts = config.database.without_db();
        assert_eq!(opts.get_username(), "test_user");
        assert_eq!(opts.get_host(), "127.0.0.1");
        assert_eq!(opts.get_port(), 5432);
        assert!(opts.get_database().is_none());
    }

    #[test]
    fn database_config_with_db_builds_connect_options_with_database() {
        let config = base_config();
        let opts = config.database.with_db();
        assert_eq!(opts.get_database(), Some("rustatsu"));
    }
}
