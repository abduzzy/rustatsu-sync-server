//! Application configuration loading (config crate: config.yaml + env overrides).
//!
//! Secrets are guarded in `Config::new` — empty values are rejected.

use anyhow::{Context as _, bail};
use config::{Config as ConfigProvider, Environment, File, FileFormat};
use secrecy::{ExposeSecret, SecretString};
use serde_aux::field_attributes::deserialize_number_from_string;
use sqlx::postgres::PgConnectOptions;
use std::path::{Path, PathBuf};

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
    /// Addresses or CIDR ranges of reverse proxies whose `X-Forwarded-For`
    /// header is believed when identifying clients for rate limiting.
    #[serde(default, deserialize_with = "deserialize_string_list")]
    pub trusted_proxies: Vec<String>,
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
    #[serde(deserialize_with = "deserialize_string_list")]
    pub allowed_origins: Vec<String>,
}

/// Accepts a YAML list or a comma-separated string. Environment variables are
/// always strings. The `config` crate's own list parsing is avoided because it
/// also converts number-like values, which would alter some passwords.
fn deserialize_string_list<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum StringOrList {
        String(String),
        List(Vec<String>),
    }

    let items = match <StringOrList as serde::Deserialize>::deserialize(deserializer)? {
        StringOrList::String(value) => value.split(',').map(str::to_string).collect(),
        StringOrList::List(values) => values,
    };

    Ok(items
        .into_iter()
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect())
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

const CONFIG_FILE: &str = "configuration/config.yaml";

/// Prefer the file under the working directory (how the container is laid
/// out). Fall back to the source tree so `cargo run` and `cargo test` work from
/// any folder.
fn config_file(working_directory: &Path) -> PathBuf {
    let local = working_directory.join(CONFIG_FILE);
    if local.is_file() {
        return local;
    }

    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).join(CONFIG_FILE)
}

impl Config {
    pub fn new() -> Result<Self, anyhow::Error> {
        let _ = dotenvy::dotenv();
        let working_directory =
            std::env::current_dir().context("Failed to determine the current directory")?;

        let config = Self::load(
            &config_file(&working_directory),
            Environment::default().separator("__"),
        )?;
        config.guard_secrets()?;

        Ok(config)
    }

    fn load(file: &Path, environment: Environment) -> Result<Self, anyhow::Error> {
        ConfigProvider::builder()
            .add_source(File::from(file).format(FileFormat::Yaml))
            .add_source(environment)
            .build()
            .with_context(|| format!("Failed to load configuration from {}", file.display()))?
            .try_deserialize()
            .context("Failed to parse configuration")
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

    fn source_file() -> PathBuf {
        config_file(Path::new("/no-such-directory"))
    }

    fn load_with_env(variables: &[(&str, &str)]) -> Config {
        let variables = variables
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        Config::load(
            &source_file(),
            Environment::default()
                .separator("__")
                .source(Some(variables)),
        )
        .expect("configuration must load")
    }

    #[test]
    fn prefers_config_file_in_working_directory() {
        let directory =
            std::env::temp_dir().join(format!("rustatsu-config-{}", uuid::Uuid::new_v4()));
        let expected = directory.join(CONFIG_FILE);
        std::fs::create_dir_all(expected.parent().unwrap()).unwrap();
        std::fs::write(&expected, "").unwrap();

        let found = config_file(&directory);
        std::fs::remove_dir_all(&directory).unwrap();

        assert_eq!(found, expected);
    }

    #[test]
    fn falls_back_to_config_file_in_source_tree() {
        assert!(source_file().is_file());
    }

    #[test]
    fn reads_cors_origins_from_comma_separated_variable() {
        let config = load_with_env(&[(
            "CORS__ALLOWED_ORIGINS",
            "https://a.example, https://b.example",
        )]);
        assert_eq!(
            config.cors.allowed_origins,
            ["https://a.example", "https://b.example"]
        );
    }

    #[test]
    fn empty_cors_variable_allows_no_origins() {
        let config = load_with_env(&[("CORS__ALLOWED_ORIGINS", "")]);
        assert!(config.cors.allowed_origins.is_empty());
    }

    #[test]
    fn reads_trusted_proxies_from_variable() {
        assert!(load_with_env(&[]).application.trusted_proxies.is_empty());

        let config = load_with_env(&[("APPLICATION__TRUSTED_PROXIES", "10.0.0.1,172.16.0.0/12")]);
        assert_eq!(
            config.application.trusted_proxies,
            ["10.0.0.1", "172.16.0.0/12"]
        );
    }

    #[test]
    fn keeps_number_like_secrets_unchanged() {
        let config = load_with_env(&[("DATABASE__PASSWORD", "0123"), ("JWT__SECRET", "1e5")]);
        assert_eq!(config.database.password.expose_secret(), "0123");
        assert_eq!(config.jwt.secret.expose_secret(), "1e5");
    }

    fn base_config() -> Config {
        let mut config = load_with_env(&[]);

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
        let config = load_with_env(&[]);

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
        let config = load_with_env(&[("APPLICATION__PORT", "9000")]);
        assert_eq!(config.application.port, 9000);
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
