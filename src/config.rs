use config::{Config, Environment};
use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct Settings {
    #[serde(default = "default_host")]
    pub app_host: String,
    #[serde(default = "default_port")]
    pub app_port: u16,
    #[serde(default = "default_environment")]
    pub app_env: String,
    #[serde(default = "default_log_level")]
    pub app_log_level: String,
    #[serde(default = "default_timezone")]
    pub app_timezone: String,

    pub database_url: String,
    #[serde(default = "default_max_connections")]
    pub database_max_connections: u32,
    #[serde(default)]
    pub database_run_migrations: bool,

    #[validate(length(min = 32, message = "JWT_SECRET must be at least 32 characters"))]
    pub jwt_secret: String,
    #[serde(default = "default_jwt_ttl")]
    pub jwt_ttl_seconds: i64,

    pub storage_endpoint: Option<String>,
    pub storage_bucket: Option<String>,
    pub storage_access_key: Option<String>,
    pub storage_secret_key: Option<String>,
    pub storage_public_base_url: Option<String>,
}

impl Settings {
    pub fn load() -> Result<Self, config::ConfigError> {
        let config = Config::builder()
            .add_source(Environment::default().try_parsing(true))
            .build()?;
        let settings: Self = config.try_deserialize()?;

        settings
            .validate()
            .map_err(|errors| config::ConfigError::Message(errors.to_string()))?;

        Ok(settings)
    }

    pub fn bind_address(&self) -> String {
        format!("{}:{}", self.app_host, self.app_port)
    }
}

fn default_host() -> String {
    "127.0.0.1".to_owned()
}

fn default_port() -> u16 {
    8080
}

fn default_environment() -> String {
    "development".to_owned()
}

fn default_log_level() -> String {
    "info".to_owned()
}

fn default_timezone() -> String {
    "Asia/Jakarta".to_owned()
}

fn default_max_connections() -> u32 {
    10
}

fn default_jwt_ttl() -> i64 {
    604_800
}
