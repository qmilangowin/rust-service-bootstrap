# Rust Bootstrap App

Production-grade Rust workspace blueprint for spinning up new microservices.

## Architecture

- **`app`** — Binary crate. Owns CLI (clap), tracing subscriber setup, signal handling, tokio runtime, bootstrap wiring.
- **`app-core`** — Library crate. Core traits (`Task`, `Service`, `AppManager`), `App` lifecycle manager, `RunningStatus`/`ServiceStatus` state machine, health endpoint, error types.

## Key Patterns

- Native async traits with `-> impl Future + Send` (RPITIT, edition 2024) — no `async_trait` crate
- `CancellationToken` for cooperative shutdown (not broadcast channels)
- `App` struct with full lifecycle: builder pattern, JoinSet-based task spawning, graceful shutdown with configurable timeout
- Actix-web for HTTP (health `:8080`, metrics `:9090`)
- `metrics` crate + `metrics-exporter-prometheus` for Prometheus exposition
- `SystemMetricsCollector` — CPU/memory via sysinfo
- `TokioMetricsCollector` — tokio runtime stats (requires `tokio_unstable`)
- Optional OpenTelemetry tracing layer (OTLP/gRPC via tonic)
- Binary owns subscriber/runtime setup; library crates only use `tracing::info!` etc.

## Conventions

- Avoid `unwrap`/`expect` — handle errors or use `BoxError::from_string`
- Production clippy lints (`unwrap_used`, `expect_used`, `panic`, `unsafe_code = "deny"`, etc.)
- `just ci` runs fmt-check → clippy → test (mirrors CI pipeline)
- Pre-commit hooks enforce fmt + clippy before push
- `rust-toolchain.toml` pins to 1.85
- `.cargo/config.toml` sets `tokio_unstable` rustflag and cargo aliases
