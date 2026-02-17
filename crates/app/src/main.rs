use app_core::AppManager;
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Rust service bootstrap")]
struct Cli {
    /// Path to the YAML configuration file
    #[arg(short, long, env = "CONFIG_PATH", default_value = "config.yaml")]
    config: PathBuf,

    /// Output logs as JSON
    #[arg(long, env = "LOG_JSON")]
    log_json: bool,

    /// Log level filter (e.g., info, debug, trace)
    #[arg(long, env = "LOG_LEVEL", default_value = "info")]
    log_level: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    // Load config from YAML file
    let config = app::load_config(&cli.config)?;

    // Init tracing first — everything after this can use tracing macros
    app::init_tracing(cli.log_json, &cli.log_level, &config.tracing);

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
