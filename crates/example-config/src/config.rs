use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    pub service_name: String,

    #[serde(default)]
    pub health: HealthConfig,

    #[serde(default)]
    pub metrics: MetricsConfig,

    #[serde(default)]
    pub tracing: TracingConfig,
    // Add domain-specific config fields below
}

#[derive(Debug, Clone, Deserialize)]
pub struct HealthConfig {
    #[serde(default = "HealthConfig::default_host")]
    pub bind_host: String,
    #[serde(default = "HealthConfig::default_port")]
    pub bind_port: u16,
}

impl Default for HealthConfig {
    fn default() -> Self {
        Self {
            bind_host: Self::default_host(),
            bind_port: Self::default_port(),
        }
    }
}

impl HealthConfig {
    fn default_host() -> String {
        "0.0.0.0".to_string()
    }
    fn default_port() -> u16 {
        8080
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct MetricsConfig {
    #[serde(default = "MetricsConfig::default_address")]
    pub server_address: String,
    #[serde(default)]
    pub namespace: String,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            server_address: Self::default_address(),
            namespace: String::new(),
        }
    }
}

impl MetricsConfig {
    fn default_address() -> String {
        "0.0.0.0:9090".to_string()
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct TracingConfig {
    #[serde(default)]
    pub enabled: bool,
    pub endpoint: Option<String>,
}
