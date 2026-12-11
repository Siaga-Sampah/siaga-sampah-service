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
    /// Base URL clients use to reach this API (used to build media URLs).
    pub public_base_url: Option<String>,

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

    // AWS-standard names injected by Neon Object Storage.
    pub aws_access_key_id: Option<String>,
    pub aws_secret_access_key: Option<String>,
    pub aws_endpoint_url_s3: Option<String>,
    pub aws_region: Option<String>,
}

/// Resolved object-storage configuration.
#[derive(Debug, Clone)]
pub struct StorageSettings {
    pub endpoint: String,
    pub bucket: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub region: String,
    pub public_base_url: Option<String>,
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

    /// AWS-standard Neon variables take precedence over the generic STORAGE_* ones.
    pub fn storage(&self) -> Option<StorageSettings> {
        Some(StorageSettings {
            endpoint: self
                .aws_endpoint_url_s3
                .clone()
                .or_else(|| self.storage_endpoint.clone())?,
            bucket: self.storage_bucket.clone()?,
            access_key_id: self
                .aws_access_key_id
                .clone()
                .or_else(|| self.storage_access_key.clone())?,
            secret_access_key: self
                .aws_secret_access_key
                .clone()
                .or_else(|| self.storage_secret_key.clone())?,
            region: self
                .aws_region
                .clone()
                .unwrap_or_else(|| "us-east-1".to_owned()),
            public_base_url: self
                .storage_public_base_url
                .clone()
                .filter(|value| !value.is_empty()),
        })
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
