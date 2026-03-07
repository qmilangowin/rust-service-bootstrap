# Rust Bootstrap App

[![Ask DeepWiki](https://deepwiki.com/badge.svg)](https://deepwiki.com/qmilangowin/rust-service-bootstrap)

Production-grade Rust microservice skeleton with lifecycle management, observability, and Docker support.

## Architecture

```
crates/
├── app/                # Binary crate — CLI, config, bootstrap wiring
│   └── src/
│       ├── main.rs         # Thin entrypoint: parse CLI → bootstrap → run
│       ├── lib.rs          # Bootstrap: health + metrics + tracing wiring
│       └── metrics.rs      # Prometheus metrics, system & tokio collectors
├── app-core/           # Library crate — lifecycle framework
│   └── src/
│       ├── lib.rs          # AppManager trait, RunningStatus, SubsystemHandle re-export
│       ├── manager.rs      # App orchestrator (tokio-graceful-shutdown backend)
│       └── health.rs       # Health HTTP endpoint (actix-web)
│
│   The crates below are example domain crates. Rename them to match your
│   service (e.g. replace "example" with "reporter", "ingestor", etc.).
│
├── example-config/     # Domain config structs (AppConfig, HealthConfig, …)
├── example-core/       # Domain error types and shared primitives
├── example-store/      # Storage trait + mockall feature-gate pattern
└── example-service/    # Domain logic wired to the store via trait abstraction
```

## Features

- **Lifecycle management** — `AppManager` trait backed by [`tokio-graceful-shutdown`](https://crates.io/crates/tokio-graceful-shutdown), subsystems as async functions
- **Health endpoint** — actix-web on `:8080/health`, backed by `RunningStatus` (200 when ready, 503 otherwise)
- **Prometheus metrics** — actix-web on `:9090/metrics`, using `metrics` crate + `metrics-exporter-prometheus`
- **System metrics** — CPU and memory gauges via `sysinfo`
- **Tokio runtime metrics** — workers, parks, steals, polls, busy duration, queue depths via `tokio-metrics`
- **OpenTelemetry tracing** — optional OTLP/gRPC export via `opentelemetry-otlp` + `tonic`
- **Structured logging** — `tracing-subscriber` with env-filter, optional JSON output
- **CLI** — `clap` with flags for ports, log level, OTel toggle, OTLP endpoint
- **Signal handling** — SIGINT/SIGTERM handled automatically by `Toplevel::catch_signals()`
- **Production lints** — 11 clippy lints + `unsafe_code = "deny"`
- **Pre-commit hooks** — fmt + clippy on push

## Quick Start

```bash
# Install pre-commit (once, if not already installed)
brew install pre-commit   # macOS
# pip install pre-commit  # alternative via pip

# Install pre-commit hooks into this repo
just pre-commit-install

# Build
just build

# Run locally
just run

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

## Endpoints

### `GET /health` (port 8080)

Returns `200 OK` when the service is ready, `503 Service Unavailable` otherwise.

```bash
curl http://localhost:8080/health
# OK
```

### `GET /metrics` (port 9090)

Prometheus exposition format. Includes system and Tokio runtime metrics:

```bash
curl http://localhost:9090/metrics
```

| Metric | Description |
|--------|-------------|
| `system_cpu_usage_percent` | Overall CPU usage |
| `system_memory_used_bytes` | Physical memory in use |
| `system_memory_total_bytes` | Total physical memory |
| `tokio_workers_count` | Number of worker threads |
| `tokio_total_busy_duration_seconds` | Time workers spent executing tasks |
| `tokio_total_polls_count` | Total task polls across workers |
| `tokio_total_park_count` | Times worker threads parked |
| `tokio_total_steal_count` | Tasks stolen between workers |
| `tokio_global_queue_depth` | Tasks in the global queue |
| `tokio_total_local_queue_depth` | Tasks in all worker local queues |
| `tokio_blocking_queue_depth` | Tasks in the blocking pool queue |
| `tokio_budget_forced_yield_count` | Forced yields due to budget |

These metrics can be scraped by **Prometheus** and visualized in **Grafana**.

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

## Cloud Run Deployment

### Configuration Options

| Approach | Best for | Code changes? |
|----------|----------|---------------|
| YAML baked into image | Non-sensitive config (ports, log level, feature flags) | No |
| Secret Manager → mounted file | Sensitive config (DB creds, API keys) | No |
| Secret Manager → env vars | Individual secrets | Requires env var support in config |

### Option 1: Baked config per environment

Add per-environment configs to the Docker image:

```dockerfile
COPY config/dev.yaml /app/config/dev.yaml
COPY config/prod.yaml /app/config/prod.yaml
```

Deploy with the appropriate config path:

```bash
gcloud run deploy rust-service-bootstrap \
  --image gcr.io/YOUR_PROJECT/rust-service-bootstrap \
  --set-env-vars="CONFIG_PATH=/app/config/prod.yaml"
```

### Option 2: Secret Manager (recommended for secrets)

Store the config YAML in Secret Manager and mount it as a file — no code changes needed:

```bash
# 1. Create the secret
gcloud secrets create my-service-config \
  --data-file=config/prod.yaml

# 2. Grant access to the Cloud Run service account
gcloud secrets add-iam-policy-binding my-service-config \
  --member="serviceAccount:YOUR_PROJECT_NUMBER-compute@developer.gserviceaccount.com" \
  --role="roles/secretmanager.secretAccessor"

# 3. Deploy with the secret mounted as a file
gcloud run deploy rust-service-bootstrap \
  --image gcr.io/YOUR_PROJECT/rust-service-bootstrap \
  --set-secrets="/app/config.yaml=my-service-config:latest" \
  --set-env-vars="CONFIG_PATH=/app/config.yaml"
```

To update config without rebuilding:

```bash
gcloud secrets versions add my-service-config \
  --data-file=config/prod-updated.yaml
```

Then redeploy to pick up the new version.

### Recommended split

Use **baked config** for non-sensitive values (ports, feature flags, service name) and **Secret Manager** for anything sensitive (credentials, tokens, API keys).

## Toolchain

| Tool | Version |
|------|---------|
| Rust | 1.85 (pinned via `rust-toolchain.toml`) |
| Edition | 2024 |
| Runtime | tokio (multi-thread, `tokio_unstable` enabled) |

## Available Commands

Run `just` to see all available recipes.
