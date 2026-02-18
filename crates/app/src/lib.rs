pub mod config;
pub mod metrics;

use app_core::health::health_subsystem;
use app_core::{App, AppManager};
use metrics::{metrics_subsystem, system_metrics_subsystem, tokio_metrics_subsystem};

pub use app_core::metrics::{MetricsConfig, MetricsHandler};
pub use config::{AppConfig, TracingConfig, load_config};
pub use metrics::PrometheusMetricsHandler;

/// Bootstrap the application with all infrastructure subsystems pre-wired.
///
/// Returns an `App` that the caller can extend with domain-specific subsystems
/// before calling `app.run()`.
///
/// # Bootstrap sequence
/// 1. Init Prometheus metrics recorder
/// 2. Register system metric descriptions
/// 3. Create `App` with health, metrics HTTP, and collector subsystems
pub fn bootstrap(config: &AppConfig) -> App {
    // 1. Init Prometheus
    let prom_handle = metrics::PrometheusMetricsHandler(metrics::init_prometheus());
    metrics::describe_system_metrics();
    metrics::describe_tokio_metrics();
    metrics::describe_retry_metrics();

    // 2. Build app
    let app = App::new();
    let running_status = app.running_status();

    // 3. Wire infrastructure subsystems
    let health_config = config.health.clone();
    let metrics_config = config.metrics.clone();
    let system_poll = config.metrics.system_poll_interval();
    let tokio_poll = config.metrics.system_poll_interval();

    app.add_subsystem("health", move |subsys| {
        Box::pin(health_subsystem(subsys, health_config, running_status))
    })
    .add_subsystem("metrics", move |subsys| {
        Box::pin(metrics_subsystem(subsys, metrics_config, prom_handle))
    })
    .add_subsystem("system_metrics_collector", move |subsys| {
        Box::pin(system_metrics_subsystem(subsys, system_poll))
    })
    .add_subsystem("tokio_metrics_collector", move |subsys| {
        Box::pin(tokio_metrics_subsystem(subsys, tokio_poll))
    })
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
