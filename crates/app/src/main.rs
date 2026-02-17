use app::{AppConfig, TracingConfig};
use app_core::AppManager;
use app_core::health::HealthConfig;
use clap::Parser;

#[derive(Parser)]
#[command(version, about = "My bootstrapped application")]
struct Cli {
    /// Output logs as JSON
    #[arg(long, env = "LOG_JSON")]
    log_json: bool,

    /// Log level filter (e.g., info, debug, trace)
    #[arg(long, env = "LOG_LEVEL", default_value = "info")]
    log_level: String,

    /// Health endpoint bind port
    #[arg(long, env = "HEALTH_PORT", default_value = "8080")]
    health_port: u16,

    /// Metrics endpoint bind port
    #[arg(long, env = "METRICS_PORT", default_value = "9090")]
    metrics_port: u16,

    /// Enable OpenTelemetry tracing export
    #[arg(long, env = "OTEL_ENABLED")]
    otel_enabled: bool,

    /// OTLP exporter endpoint
    #[arg(
        long,
        env = "OTEL_EXPORTER_OTLP_ENDPOINT",
        default_value = "http://localhost:4317"
    )]
    otlp_endpoint: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let tracing_config = TracingConfig {
        enabled: cli.otel_enabled,
        otlp_endpoint: cli.otlp_endpoint,
    };

    // Init tracing first — everything after this can use tracing macros
    app::init_tracing(cli.log_json, &cli.log_level, &tracing_config);

    let config = AppConfig {
        service_name: env!("CARGO_PKG_NAME").to_string(),
        health: HealthConfig {
            bind_port: cli.health_port,
            ..HealthConfig::default()
        },
        metrics: app::metrics::MetricsConfig {
            bind_port: cli.metrics_port,
            ..app::metrics::MetricsConfig::default()
        },
        tracing: tracing_config,
    };

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    runtime.block_on(async {
        // Bootstrap wires health, metrics, and system metrics collector
        let app = app::bootstrap(&config);
        let token = app.cancellation_token();

        tokio::spawn(async move {
            shutdown_signal().await;
            token.cancel();
        });

        tracing::info!(service = %config.service_name, "application starting");

        // Domain-specific tasks/services would be added here:
        // let app = app.add_service("my-grpc".to_string(), my_grpc_service);

        app.run().await
    })?;

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            tracing::error!(error = %e, "failed to listen for SIGINT");
        }
    };

    #[cfg(unix)]
    {
        let terminate = async {
            match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
                Ok(mut signal) => {
                    signal.recv().await;
                }
                Err(e) => {
                    tracing::error!(error = %e, "failed to register SIGTERM handler");
                    std::future::pending::<()>().await;
                }
            }
        };

        tokio::select! {
            () = ctrl_c => tracing::info!("received SIGINT"),
            () = terminate => tracing::info!("received SIGTERM"),
        }
    }

    #[cfg(not(unix))]
    {
        ctrl_c.await;
        tracing::info!("received SIGINT");
    }
}
