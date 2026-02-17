pub mod metrics;

use app_core::health::{HealthConfig, HealthService};
use app_core::{App, AppManager};
use metrics::{MetricsConfig, MetricsService, SystemMetricsCollector, TokioMetricsCollector};
use serde::Deserialize;

/// Top-level application configuration.
///
/// In production this would be loaded from a YAML/TOML config file.
/// For the bootstrap, we construct it from CLI args with sensible defaults.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    pub service_name: String,

    /// Health endpoint settings
    #[serde(default)]
    pub health: HealthConfig,

    /// Metrics endpoint settings
    #[serde(default)]
    pub metrics: MetricsConfig,

    /// Tracing / OpenTelemetry settings
    #[serde(default)]
    pub tracing: TracingConfig,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct TracingConfig {
    /// Whether OpenTelemetry export is enabled
    #[serde(default)]
    pub enabled: bool,

    /// OTLP endpoint (e.g. "http://localhost:4317")
    #[serde(default = "default_otlp_endpoint")]
    pub otlp_endpoint: String,
}

fn default_otlp_endpoint() -> String {
    "http://localhost:4317".to_string()
}

/// Bootstrap the application with all infrastructure services pre-wired.
///
/// Returns an `App` that the caller can extend with domain-specific tasks/services
/// before calling `app.run()`.
///
/// # Bootstrap sequence
/// 1. Init Prometheus metrics recorder
/// 2. Register system metric descriptions
/// 3. Create `App` with health, metrics HTTP, and system metrics collector
pub fn bootstrap(config: &AppConfig) -> App {
    // 1. Init Prometheus
    let prom_handle = metrics::init_prometheus();
    metrics::describe_system_metrics();
    metrics::describe_tokio_metrics();

    // 2. Build app
    let app = App::new();
    let running_status = app.running_status();

    // 3. Wire infrastructure services
    let health_service = HealthService::new(config.health.clone(), running_status);

    let metrics_service = MetricsService::new(config.metrics.clone(), prom_handle);

    let system_metrics_collector =
        SystemMetricsCollector::new(config.metrics.system_poll_interval());

    let tokio_metrics_collector = TokioMetricsCollector::new(config.metrics.system_poll_interval());

    app.add_service("health".to_string(), health_service)
        .add_service("metrics".to_string(), metrics_service)
        .add_task(system_metrics_collector)
        .add_task(tokio_metrics_collector)
}

/// Initialize the tracing subscriber.
///
/// Supports JSON or pretty-print output, with an optional OpenTelemetry layer.
pub fn init_tracing(log_json: bool, log_level: &str, otel_config: &TracingConfig) {
    use opentelemetry::trace::TracerProvider;
    use tracing_subscriber::EnvFilter;
    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::util::SubscriberInitExt;

    let env_filter = EnvFilter::try_new(log_level).unwrap_or_else(|_| EnvFilter::new("info"));

    let otel_layer = if otel_config.enabled {
        #[allow(clippy::expect_used)]
        let otlp_exporter = opentelemetry_otlp::SpanExporter::builder()
            .with_tonic()
            .build()
            .expect("failed to create OTLP exporter");

        let tracer_provider = opentelemetry_sdk::trace::SdkTracerProvider::builder()
            .with_batch_exporter(otlp_exporter)
            .build();

        Some(
            tracing_opentelemetry::layer()
                .with_tracer(tracer_provider.tracer("rust-service-bootstrap")),
        )
    } else {
        None
    };

    let registry = tracing_subscriber::registry()
        .with(env_filter)
        .with(otel_layer);

    if log_json {
        registry
            .with(tracing_subscriber::fmt::layer().json())
            .init();
    } else {
        registry.with(tracing_subscriber::fmt::layer()).init();
    }
}
