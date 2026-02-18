# Rust Template Delta Plan

Gaps between `rust-project-template` and the dcm/dco reporter skeleton standard.
Work these in order — each group builds on the previous.

---

## Group 1 — Structural (Do First)

These are load-bearing changes. Everything else depends on getting the layout right.

### 1.1 Convert to Cargo Workspace

**Current:** Single-crate project with `service/Cargo.toml`.

**Target:** Multi-crate workspace rooted at `Cargo.toml`.

Replace the root `Cargo.toml` with:

```toml
[workspace]
members = ["crates/*"]
resolver = "2"

[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.85"

[workspace.dependencies]
# Internal — always path deps
{{project_name}}-config  = { path = "crates/{{project_name}}-config" }
{{project_name}}-core    = { path = "crates/{{project_name}}-core" }
{{project_name}}-service = { path = "crates/{{project_name}}-service" }
{{project_name}}-store   = { path = "crates/{{project_name}}-store" }

# External — pin all versions here; crates reference with `dep.workspace = true`
tokio        = { version = "1", features = ["full"] }
serde        = { version = "1", features = ["derive"] }
serde_yaml   = "0.9"
thiserror    = "2"
anyhow       = "1"
tracing      = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
clap         = { version = "4", features = ["derive"] }
async-trait  = "0.1"
mockall      = "0.13"

[workspace.lints.clippy]
unwrap_used = "warn"
```

### 1.2 Create the Crate Skeleton

Create these directories and stub files. The `cargo-generate` template needs a
placeholder for each.

```
crates/
├── app/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs       # CLI entry, calls run()
│       └── lib.rs        # Bootstrap sequence
├── {{project_name}}-config/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       └── config.rs     # AppConfig struct
├── {{project_name}}-core/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       └── error.rs      # Domain error types
├── {{project_name}}-service/
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs
└── {{project_name}}-store/
    ├── Cargo.toml
    └── src/
        └── lib.rs
```

**Dependency graph rules — enforced by what each crate's `Cargo.toml` lists:**

- `core` → no internal deps
- `config` → no internal deps
- `store` → `core`
- `service` → `core`, `store` (via trait abstractions only)
- `app` → all four

### 1.3 Update `cargo-generate.toml` Placeholders

Add `service_name` (short identifier used for crate naming):

```toml
[template]
cargo_generate_version = ">=0.18.0"

[placeholders.project_name]
type = "string"
prompt = "Project name (kebab-case, used for repo and binary)?"
regex = "^[a-z][a-z0-9-]*$"

[placeholders.service_name]
type = "string"
prompt = "Service short name (used for crate naming, e.g. 'reporter')?"
regex = "^[a-z][a-z0-9-]*$"

[placeholders.project_description]
type = "string"
prompt = "Project description?"
default = "A Rust microservice"

[placeholders.author_name]
type = "string"
prompt = "Author name?"
default = "{{authors}}"
```

Remove `use_async` — it's not a conditional anymore; tokio is always present.

---

## Group 2 — Build Configuration

### 2.1 Add `.cargo/config.toml`

Create `.cargo/config.toml`:

```toml
[alias]
ci-check  = "check --all --all-targets --all-features"
ci-clippy = "clippy --all --all-targets --all-features -- -Dwarnings -Adeprecated"
ci-fmt    = "fmt --all -- --check"

[net]
git-fetch-with-cli = true

[build]
# Required for Tokio runtime metrics
rustflags    = ["--cfg", "tokio_unstable"]
rustdocflags = ["--cfg", "tokio_unstable"]

# Production target — tune CPU features for your deployment target
[target.x86_64-unknown-linux-gnu]
rustflags = [
    "--cfg", "tokio_unstable",
    "-Ctarget-cpu=skylake",
    "-Ctarget-feature=+aes,+avx2,+ssse3,+sse4.1,+sse4.2",
]
```

### 2.2 Add Release Profile to Workspace `Cargo.toml`

```toml
[profile.release]
lto           = "thin"
codegen-units = 1
panic         = "abort"   # Prevents unwinding attacks; smaller binary
strip         = "symbols"
```

### 2.3 Add `.cargo/audit.toml`

```toml
[advisories]
ignore = [
    # RUSTSEC-XXXX-XXXX — <reason>
]
```

---

## Group 3 — Observability Stubs

Every service needs these from commit zero. Wire them as empty stubs in the template
so they're never forgotten.

### 3.1 `AppConfig` Mandatory Fields

In `crates/{{project_name}}-config/src/config.rs`:

```rust
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    pub service_name: String,

    #[serde(default)]
    pub health: HealthConfig,

    #[serde(default)]
    pub metrics: MetricsConfig,

    #[serde(default)]
    pub tracing: TracingConfig,
    // Add domain-specific config fields below
}

#[derive(Debug, Clone, Deserialize)]
pub struct HealthConfig {
    #[serde(default = "HealthConfig::default_host")]
    pub bind_host: String,
    #[serde(default = "HealthConfig::default_port")]
    pub bind_port: u16,
}

impl Default for HealthConfig {
    fn default() -> Self {
        Self {
            bind_host: Self::default_host(),
            bind_port: Self::default_port(),
        }
    }
}

impl HealthConfig {
    fn default_host() -> String { "0.0.0.0".to_string() }
    fn default_port() -> u16 { 8080 }
}

#[derive(Debug, Clone, Deserialize)]
pub struct MetricsConfig {
    #[serde(default = "MetricsConfig::default_address")]
    pub server_address: String,
    #[serde(default)]
    pub namespace: String,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            server_address: Self::default_address(),
            namespace: String::new(),
        }
    }
}

impl MetricsConfig {
    fn default_address() -> String { "0.0.0.0:9090".to_string() }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct TracingConfig {
    #[serde(default)]
    pub enabled: bool,
    pub endpoint: Option<String>,
}
```

### 3.2 Bootstrap Sequence Stub

In `crates/app/src/lib.rs`:

```rust
//! Application bootstrap.
//!
//! Bootstrap order:
//!   1. Parse CLI args
//!   2. Init logging
//!   3. Load config
//!   4. Init tracing (OpenTelemetry)
//!   5. Start health endpoint
//!   6. Start metrics endpoint
//!   7. Wire domain services
//!   8. Run task manager (blocks until shutdown)

use anyhow::Result;
use tokio_util::sync::CancellationToken;
use tracing::info;
use {{project_name | snake_case}}_config::AppConfig;

pub async fn run(config: AppConfig) -> Result<()> {
    let cancellation_token = CancellationToken::new();

    // TODO: init OpenTelemetry tracing if config.tracing.enabled

    // TODO: start health HTTP server on config.health.bind_port

    // TODO: start Prometheus metrics server on config.metrics.server_address

    // TODO: wire domain-specific services and register their tasks

    info!("Service started, waiting for shutdown signal");

    // Signal handler — cancel token on SIGTERM / SIGINT
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            info!("Received SIGINT, shutting down");
        }
        _ = async {
            #[cfg(unix)]
            {
                let mut sigterm = tokio::signal::unix::signal(
                    tokio::signal::unix::SignalKind::terminate()
                ).expect("failed to install SIGTERM handler");
                sigterm.recv().await;
            }
            #[cfg(not(unix))]
            std::future::pending::<()>().await;
        } => {
            info!("Received SIGTERM, shutting down");
        }
    }

    cancellation_token.cancel();

    // TODO: await task manager shutdown with timeout

    Ok(())
}
```

In `crates/app/src/main.rs`:

```rust
use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    #[arg(short, long, default_value = "config.yaml")]
    config: std::path::PathBuf,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Init structured logging before anything else
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .json()
        .init();

    let args = Args::parse();
    let config_str = std::fs::read_to_string(&args.config)?;
    let config = serde_yaml::from_str(&config_str)?;

    app::run(config).await
}
```

### 3.3 Local Config Stub

Create `docker/local/config.yaml`:

```yaml
service_name: "{{project_name}}"

health:
  bind-host: "0.0.0.0"
  bind-port: 8080

metrics:
  server-address: "0.0.0.0:9090"
  namespace: "{{project_name}}"

tracing:
  enabled: false
```

---

## Group 4 — Docker & Local Dev Stack

### 4.1 Directory Layout

```
docker/
├── Dockerfile
├── entrypoint.sh
└── local/
    ├── config.yaml          # (created in 3.3)
    ├── docker-compose.yaml
    ├── logging.toml         # Optional: local log level overrides
    └── data/
        └── .gitkeep
```

### 4.2 `Dockerfile`

```dockerfile
FROM rust:1.85-slim AS builder

WORKDIR /build
COPY . .
RUN cargo build --release --bin app

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /build/target/release/app /app/{{project_name}}
COPY docker/entrypoint.sh /entrypoint.sh
RUN chmod +x /entrypoint.sh

EXPOSE 8080 9090

ENTRYPOINT ["/entrypoint.sh"]
```

### 4.3 `entrypoint.sh`

```bash
#!/bin/bash
set -euo pipefail

readonly APP="${APP:-/app/{{project_name}}}"
readonly CONFIG="${CONFIG:-/secrets/config.yaml}"

export RUST_BACKTRACE=1

exec ${APP} --config ${CONFIG}
```

### 4.4 `docker-compose.yaml` Stub

```yaml
name: {{project_name}}-local

services:
  # Add external dependencies here (database, message broker, etc.)
  # Example shown for reference:
  #
  # postgres:
  #   image: postgres:16-alpine
  #   ports:
  #     - "5432:5432"
  #   environment:
  #     POSTGRES_PASSWORD: localdev
  #     POSTGRES_DB: {{project_name}}
  #   healthcheck:
  #     test: ["CMD-SHELL", "pg_isready -U postgres"]
  #     interval: 5s
  #     timeout: 5s
  #     retries: 5
  #   volumes:
  #     - pgdata:/var/lib/postgresql/data
  #     - ./init:/docker-entrypoint-initdb.d
  #   networks:
  #     - backend

# volumes:
#   pgdata:

networks:
  backend:
    driver: bridge
```

---

## Group 5 — Justfile & CI Upgrades

### 5.1 Justfile — Replace Current

The current justfile uses `cargo fmt/clippy` directly. Replace with the CI-alias
pattern so local and CI run identically:

```just
default:
    @just --list

# --- Build ---
build:
    cargo build --workspace
build-release:
    cargo build --workspace --release
check:
    cargo ci-check
clean:
    cargo clean

# --- Quality (matches CI exactly) ---
fmt:
    cargo fmt --all
fmt-check:
    cargo ci-fmt
clippy:
    cargo ci-clippy
test:
    cargo test --workspace
audit:
    cargo audit
ci: fmt-check clippy test
    @echo "✓ All CI checks passed"

# --- Run ---
run:
    cargo run --bin app -- --config docker/local/config.yaml

# --- Observability ---
health:
    curl -sf http://127.0.0.1:8080/health && echo " OK"
metrics:
    curl -s http://127.0.0.1:9090/metrics | head -40

# --- Docker ---
docker-build tag="latest":
    docker build -t {{project_name}}:{{tag}} -f docker/Dockerfile .
stack-up:
    docker compose -f docker/local/docker-compose.yaml up -d
stack-down:
    docker compose -f docker/local/docker-compose.yaml down
stack-logs:
    docker compose -f docker/local/docker-compose.yaml logs -f
stack-reset:
    docker compose -f docker/local/docker-compose.yaml down -v

# --- Pre-commit ---
pre-commit-install:
    pre-commit install
pre-commit-run:
    pre-commit run --all-files

# --- Dependencies ---
update:
    cargo update
outdated:
    cargo outdated
```

### 5.2 GitHub Actions — Add `cargo audit`

Add to `.github/workflows/ci.yml` (or equivalent):

```yaml
audit:
  name: Security Audit
  runs-on: ubuntu-latest
  steps:
    - uses: actions/checkout@v4
    - uses: dtolnay/rust-toolchain@stable
    - uses: rustsec/audit-check@v1
      with:
        token: ${{ secrets.GITHUB_TOKEN }}
```

---

## Group 6 — Pre-commit & Lint Upgrades

### 6.1 `.pre-commit-config.yaml` — Harden

Replace the `doublify/pre-commit-rust` third-party hooks with local hooks.
Add the missing general-purpose checks:

```yaml
repos:
  - repo: https://github.com/pre-commit/pre-commit-hooks
    rev: v6.0.0
    hooks:
      - id: end-of-file-fixer
      - id: mixed-line-ending
      - id: check-executables-have-shebangs
      - id: check-merge-conflict
      - id: check-case-conflict
      - id: trailing-whitespace
        args: [--markdown-linebreak-ext=md]
      - id: no-commit-to-branch
        args: ["--branch", "main", "--branch", "master"]
      - id: check-added-large-files
        args: ["--maxkb=1000"]
      - id: check-json
      - id: check-yaml
      - id: check-toml

  - repo: local
    hooks:
      - id: cargo-fmt
        name: cargo fmt
        entry: cargo fmt
        language: system
        types: [rust]
        args: ["--all", "--"]
        fail_fast: true
        stages: [pre-commit, pre-push]

      - id: cargo-clippy
        name: cargo clippy
        entry: cargo ci-clippy
        language: system
        types: [rust]
        pass_filenames: false
        fail_fast: true
        stages: [pre-push]

  - repo: https://github.com/commitizen-tools/commitizen
    rev: v4.1.0
    hooks:
      - id: commitizen
        stages: [commit-msg]
```

Note: clippy is on `pre-push` not `pre-commit` — it's too slow for every commit
but you still want it before the push lands.

---

## Group 7 — Testing Conventions

### 7.1 `mockall` Feature Gate Pattern

In any trait crate (typically `store`), add to `Cargo.toml`:

```toml
[features]
test-utils = ["dep:mockall"]

[dev-dependencies]
mockall.workspace = true

[dependencies]
mockall = { workspace = true, optional = true }
```

And on the trait:

```rust
#[cfg_attr(any(test, feature = "test-utils"), mockall::automock)]
#[async_trait::async_trait]
pub trait YourStore: Send + Sync {
    async fn find_by_id(&self, id: i64) -> Result<Option<YourEntity>>;
}
```

---

## Fix: Remove `Cargo.lock` from `.gitignore`

**This is a correctness bug.** `Cargo.lock` must be committed for binary/service
crates to ensure reproducible builds in CI and on Cloud Run.

Remove this line from `.gitignore`:

```
Cargo.lock   ← DELETE THIS LINE
```

The current template is a service template, not a library template. Library crates
omit `Cargo.lock`; service crates commit it.

---

## Summary: File Changes

| File | Action |
|---|---|
| `Cargo.toml` | Replace with workspace root |
| `cargo-generate.toml` | Add `service_name` placeholder, remove `use_async` |
| `.cargo/config.toml` | Create (CI aliases, tokio_unstable, target flags) |
| `.cargo/audit.toml` | Create (empty ignore list) |
| `.gitignore` | Remove `Cargo.lock` |
| `justfile` | Replace with CI-alias pattern + observability + docker targets |
| `.pre-commit-config.yaml` | Replace third-party rust hooks with local hooks; harden general hooks |
| `crates/app/src/main.rs` | Create (CLI + logging init) |
| `crates/app/src/lib.rs` | Create (bootstrap stub) |
| `crates/{{svc}}-config/src/config.rs` | Create (AppConfig with health/metrics/tracing) |
| `crates/{{svc}}-core/src/error.rs` | Create (domain error stub) |
| `crates/{{svc}}-service/src/lib.rs` | Create (empty stub) |
| `crates/{{svc}}-store/src/lib.rs` | Create (empty stub with trait example) |
| `docker/Dockerfile` | Create |
| `docker/entrypoint.sh` | Create |
| `docker/local/config.yaml` | Create |
| `docker/local/docker-compose.yaml` | Create (stub with commented example) |
| `.github/workflows/ci.yml` | Add `cargo audit` job |

---

## Port Convention (Preserve in Template)

| Port | Purpose |
|---|---|
| `8080` | Health check endpoint |
| `9090` | Prometheus metrics |
| Application-specific | gRPC / HTTP API |
