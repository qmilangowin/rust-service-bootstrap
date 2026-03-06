pub mod config;
pub mod metrics;

use app_core::health::health_subsystem;
use app_core::{App, AppManager, BoxError};
use metrics::{metrics_subsystem, system_metrics_subsystem, tokio_metrics_subsystem};
use opentelemetry_sdk::trace::SdkTracerProvider;

pub use app_core::metrics::{MetricsConfig, MetricsHandler};
pub use config::{AppConfig, ConfigError, TracingConfig, load_config};
pub use metrics::PrometheusMetricsHandler;

/// Bootstrap the application with all infrastructure subsystems pre-wired.
///
/// Returns an `App` that the caller can extend with domain-specific subsystems
/// before calling `app.run()`.
///
/// Pass the `SdkTracerProvider` returned by [`init_tracing`] so the bootstrap
/// can register a shutdown subsystem that flushes pending OTel spans before
/// the process exits.
///
/// # Bootstrap sequence
/// 1. Init Prometheus metrics recorder
/// 2. Register system metric descriptions
/// 3. Create `App` with health, metrics HTTP, collector, and (optionally) OTel-flush subsystems
pub fn bootstrap(config: &AppConfig, otel_provider: Option<SdkTracerProvider>) -> App {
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
    let tokio_poll = config.metrics.tokio_poll_interval();

    let app = app
        .add_subsystem("health", move |subsys| {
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
        });

    // 4. If OTel tracing is enabled, register a shutdown subsystem that flushes
    //    pending spans before the process exits.
    if let Some(provider) = otel_provider {
        app.add_subsystem("otel-flush", move |subsys| {
            Box::pin(async move {
                subsys.on_shutdown_requested().await;
                if let Err(e) = provider.shutdown() {
                    tracing::warn!(error = ?e, "OpenTelemetry provider flush failed on shutdown");
                }
                Ok::<(), BoxError>(())
            })
        })
    } else {
        app
    }
}

/// Initialize the tracing subscriber.
///
/// Returns the [`SdkTracerProvider`] when OTel export is enabled — callers must
/// pass it to [`bootstrap`] so it is flushed on graceful shutdown. Returns
/// `None` when OTel is disabled.
///
/// Supports JSON or pretty-print output.
pub fn init_tracing(
    log_json: bool,
    log_level: &str,
    otel_config: &TracingConfig,
) -> Result<Option<SdkTracerProvider>, Box<dyn std::error::Error>> {
    use opentelemetry::trace::TracerProvider;
    use tracing_subscriber::EnvFilter;
    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::util::SubscriberInitExt;

    let env_filter = EnvFilter::try_new(log_level).unwrap_or_else(|_| EnvFilter::new("info"));

    let (otel_layer, otel_provider) = if otel_config.enabled {
        let otlp_exporter = opentelemetry_otlp::SpanExporter::builder()
            .with_tonic()
            .build()?;

        let provider = opentelemetry_sdk::trace::SdkTracerProvider::builder()
            .with_batch_exporter(otlp_exporter)
            .build();

        let tracer = provider.tracer("rust-service-bootstrap");
        let layer = tracing_opentelemetry::layer().with_tracer(tracer);
        (Some(layer), Some(provider))
    } else {
        (None, None)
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

    Ok(otel_provider)
}
