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

    // Init tracing first — everything after this can use tracing macros.
    // Returns the OTel provider when enabled so bootstrap can flush it on shutdown.
    let otel_provider = app::init_tracing(cli.log_json, &cli.log_level, &config.tracing)?;

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    runtime.block_on(async {
        tracing::info!(service = %config.service_name, "application starting");

        // Bootstrap wires health, metrics, collector, and OTel-flush subsystems.
        // Register domain-specific metric descriptions before adding subsystems:
        //   example_service::grpc_metrics::describe_grpc_metrics();
        //
        // Domain-specific subsystems would be added here:
        //   let app = app.add_subsystem("my-grpc", |subsys| my_grpc(subsys));
        let app = app::bootstrap(&config, otel_provider);

        // Toplevel handles SIGINT/SIGTERM and graceful shutdown internally.
        app.run().await
    })?;

    Ok(())
}
