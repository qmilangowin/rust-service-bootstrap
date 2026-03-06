//! Metrics configuration and the [`MetricsHandler`] trait.
//!
//! [`MetricsConfig`] is the canonical config for the metrics HTTP endpoint,
//! shared across `app-core` and any consumer crate.
//!
//! [`MetricsHandler`] is a trait that abstracts rendering metrics output,
//! decoupling the HTTP framework from the metrics backend. Implement it to
//! plug in any HTTP server (actix-web, axum, hyper, etc.).
//!
//! # Example
//!
//! ```ignore
//! use app_core::metrics::{MetricsConfig, MetricsHandler};
//!
//! struct MyHandler(PrometheusHandle);
//!
//! impl MetricsHandler for MyHandler {
//!     fn render(&self) -> String {
//!         self.0.render()
//!     }
//! }
//! ```

use std::time::Duration;

/// Configuration for the metrics HTTP endpoint.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct MetricsConfig {
    #[serde(default = "MetricsConfig::default_host")]
    pub bind_host: String,
    #[serde(default = "MetricsConfig::default_port")]
    pub bind_port: u16,
    /// How often to collect system metrics (CPU, memory). Defaults to 5s.
    #[serde(default = "MetricsConfig::default_poll_secs")]
    pub system_poll_interval_secs: u64,
    /// How often to collect Tokio runtime metrics. Defaults to 5s.
    #[serde(default = "MetricsConfig::default_poll_secs")]
    pub tokio_poll_interval_secs: u64,
}

impl MetricsConfig {
    fn default_host() -> String {
        "0.0.0.0".to_string()
    }

    fn default_port() -> u16 {
        9090
    }

    fn default_poll_secs() -> u64 {
        5
    }

    pub fn system_poll_interval(&self) -> Duration {
        Duration::from_secs(self.system_poll_interval_secs)
    }

    pub fn tokio_poll_interval(&self) -> Duration {
        Duration::from_secs(self.tokio_poll_interval_secs)
    }
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            bind_host: Self::default_host(),
            bind_port: Self::default_port(),
            system_poll_interval_secs: Self::default_poll_secs(),
            tokio_poll_interval_secs: Self::default_poll_secs(),
        }
    }
}

/// Abstracts rendering of metrics output, decoupling the HTTP framework from
/// the metrics backend.
///
/// Implement this trait to plug in any HTTP server or metrics exporter.
/// The default implementation in `app` uses `metrics-exporter-prometheus`.
pub trait MetricsHandler: Send + Sync + 'static {
    /// Render the current metrics snapshot as a string (e.g. Prometheus
    /// exposition format).
    fn render(&self) -> String;
}
