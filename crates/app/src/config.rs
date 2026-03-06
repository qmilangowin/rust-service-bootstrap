use app_core::health::HealthConfig;
use serde::Deserialize;
use std::path::Path;

use app_core::metrics::MetricsConfig;

/// Top-level application configuration.
///
/// Loaded from a YAML config file via [`load_config`]. CLI args and env vars
/// can override individual fields after loading.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    /// Logical service name (used in tracing, logs, metrics labels).
    pub service_name: String,

    /// Health endpoint settings.
    #[serde(default)]
    pub health: HealthConfig,

    /// Metrics endpoint settings.
    #[serde(default)]
    pub metrics: MetricsConfig,

    /// Tracing / OpenTelemetry settings.
    #[serde(default)]
    pub tracing: TracingConfig,

    /// Database connection settings.
    ///
    /// Optional — omit entirely if the service doesn't use a database.
    #[serde(default)]
    pub database: Option<DatabaseConfig>,
}

/// Example database configuration.
///
/// Demonstrates how domain-specific sub-configs compose into [`AppConfig`].
/// Replace or extend this with your actual database driver's config.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DatabaseConfig {
    /// Database host (e.g. `"localhost"`).
    pub host: String,

    /// Database port.
    #[serde(default = "default_db_port")]
    pub port: u16,

    /// Database name.
    pub name: String,

    /// Database user.
    pub user: String,

    /// Database password.
    ///
    /// In production, prefer injecting via environment variable or secrets manager.
    #[serde(default)]
    pub password: String,

    /// Maximum number of connections in the pool.
    #[serde(default = "default_max_connections")]
    pub max_connections: u32,

    /// Whether the connection should use TLS.
    #[serde(default)]
    pub require_tls: bool,
}

/// Configuration for OpenTelemetry tracing export.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TracingConfig {
    /// Whether OpenTelemetry export is enabled.
    #[serde(default)]
    pub enabled: bool,

    /// OTLP endpoint (e.g. `"http://localhost:4317"`).
    #[serde(default = "default_otlp_endpoint")]
    pub otlp_endpoint: String,
}

impl Default for TracingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            otlp_endpoint: default_otlp_endpoint(),
        }
    }
}

fn default_otlp_endpoint() -> String {
    "http://localhost:4317".to_string()
}

fn default_db_port() -> u16 {
    5432
}

fn default_max_connections() -> u32 {
    10
}

/// Errors that can occur when loading configuration.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("failed to read config file '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse config file '{path}': {source}")]
    Parse {
        path: String,
        #[source]
        source: serde_yaml::Error,
    },
}

/// Load application config from a YAML file.
///
/// # Errors
///
/// Returns [`ConfigError::Io`] if the file cannot be read, or
/// [`ConfigError::Parse`] if the YAML is invalid or doesn't match the schema.
pub fn load_config(path: &Path) -> Result<AppConfig, ConfigError> {
    let contents = std::fs::read_to_string(path).map_err(|source| ConfigError::Io {
        path: path.display().to_string(),
        source,
    })?;
    let config: AppConfig =
        serde_yaml::from_str(&contents).map_err(|source| ConfigError::Parse {
            path: path.display().to_string(),
            source,
        })?;
    Ok(config)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn test_load_minimal_config() {
        let yaml = r#"
service_name: test-service
"#;
        let config: AppConfig = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(config.service_name, "test-service");
        assert_eq!(config.health.bind_port, 8080);
        assert_eq!(config.metrics.bind_port, 9090);
        assert!(!config.tracing.enabled);
    }

    #[test]
    fn test_load_full_config() {
        let yaml = r#"
service_name: my-app
health:
  bind_host: "127.0.0.1"
  bind_port: 8081
metrics:
  bind_host: "127.0.0.1"
  bind_port: 9091
  system_poll_interval_secs: 10
tracing:
  enabled: true
  otlp_endpoint: "http://otel:4317"
database:
  host: "localhost"
  port: 3306
  name: "mydb"
  user: "admin"
  password: "secret"
  max_connections: 20
  require_tls: true
"#;
        let config: AppConfig = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(config.service_name, "my-app");
        assert_eq!(config.health.bind_port, 8081);
        assert_eq!(config.metrics.bind_port, 9091);
        assert_eq!(config.metrics.system_poll_interval_secs, 10);
        assert!(config.tracing.enabled);
        assert_eq!(config.tracing.otlp_endpoint, "http://otel:4317");

        let db = config.database.unwrap();
        assert_eq!(db.host, "localhost");
        assert_eq!(db.port, 3306);
        assert_eq!(db.name, "mydb");
        assert_eq!(db.max_connections, 20);
        assert!(db.require_tls);
    }

    #[test]
    fn test_database_config_optional() {
        let yaml = r#"
service_name: no-db-service
"#;
        let config: AppConfig = serde_yaml::from_str(yaml).unwrap();
        assert!(config.database.is_none());
    }

    #[test]
    fn test_deny_unknown_fields() {
        let yaml = r#"
service_name: test
bogus_field: true
"#;
        let result = serde_yaml::from_str::<AppConfig>(yaml);
        assert!(result.is_err());
    }
}
