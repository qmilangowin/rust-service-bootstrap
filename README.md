# Rust Bootstrap App

Production-grade Rust microservice skeleton with lifecycle management, observability, and Docker support.

## Architecture

```
crates/
├── app/            # Binary crate — CLI, config, bootstrap wiring
│   └── src/
│       ├── main.rs       # Thin entrypoint: parse CLI → bootstrap → run
│       ├── lib.rs        # Bootstrap: health + metrics + tracing wiring
│       └── metrics.rs    # Prometheus metrics, system & tokio collectors
└── app-core/       # Library crate — lifecycle framework
    └── src/
        ├── lib.rs        # Task, Service, AppManager traits, RunningStatus
        ├── manager.rs    # App orchestrator, graceful shutdown
        └── health.rs     # Health HTTP endpoint (actix-web)
```

## Features

- **Lifecycle management** — `Task` and `Service` traits, `App` orchestrator with JoinSet-based execution and graceful shutdown
- **Health endpoint** — actix-web on `:8080/health`, backed by `RunningStatus` (200 when ready, 503 otherwise)
- **Prometheus metrics** — actix-web on `:9090/metrics`, using `metrics` crate + `metrics-exporter-prometheus`
- **System metrics** — CPU and memory gauges via `sysinfo`
- **Tokio runtime metrics** — workers, parks, steals, polls, busy duration, queue depths via `tokio-metrics`
- **OpenTelemetry tracing** — optional OTLP/gRPC export via `opentelemetry-otlp` + `tonic`
- **Structured logging** — `tracing-subscriber` with env-filter, optional JSON output
- **CLI** — `clap` with flags for ports, log level, OTel toggle, OTLP endpoint
- **Signal handling** — SIGINT/SIGTERM → `CancellationToken` cooperative shutdown
- **Production lints** — 11 clippy lints + `unsafe_code = "deny"`
- **Pre-commit hooks** — fmt + clippy on push

## Quick Start

```bash
# Install pre-commit hooks
just install-precommit

# Build
just build

# Run locally
just run-local

# Check health & metrics
just health
just metrics

# Run CI checks locally
just ci
```

## Ports

| Port | Purpose |
|------|---------|
| 8080 | Health check endpoint (`/health`) |
| 9090 | Prometheus metrics (`/metrics`) |

## Docker

```bash
# Build image
just docker-build

# Start local stack (app + config)
just stack-up

# View logs
just stack-logs

# Stop and clean up
just stack-reset
```

## Toolchain

| Tool | Version |
|------|---------|
| Rust | 1.85 (pinned via `rust-toolchain.toml`) |
| Edition | 2024 |
| Runtime | tokio (multi-thread, `tokio_unstable` enabled) |

## Available Commands

Run `just` to see all available recipes.
