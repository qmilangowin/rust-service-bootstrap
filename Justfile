# List all available recipes
default:
    @just --list

# --- Pre-commit ---

# Install pre-commit hooks
pre-commit-install:
    pre-commit install
    pre-commit install --hook-type pre-push

# Run pre-commit on all files
pre-commit-run:
    pre-commit run --all-files

# --- Build ---

# Build the project
build:
    cargo build --workspace

# Build in release mode
build-release:
    cargo build --workspace --release

# Check the project compiles without building
check:
    cargo check --workspace

# Check all targets
check-all:
    cargo ci-check

# Clean build artifacts
clean:
    cargo clean

# --- Quality ---

# Format code
fmt:
    cargo fmt

# Check formatting without making changes
fmt-check:
    cargo ci-fmt

# Run clippy linter
clippy:
    cargo ci-clippy

# Run tests
test:
    cargo test --workspace

# Run tests with output
test-verbose:
    cargo test --workspace -- --nocapture

# Run security audit
audit:
    cargo audit

# Run what CI runs: format check, clippy, test
ci: fmt-check clippy test
    @echo "✓ All checks passed!"

# --- Run ---

# Run the application (uses local config by default)
run *ARGS:
    cargo run --bin rust-service-bootstrap -- --config docker/local/config.yaml {{ARGS}}

# --- Observability ---

# Check health endpoint
health:
    curl -s http://127.0.0.1:8080/health && echo " OK"

# Fetch Prometheus metrics
metrics:
    curl -s http://127.0.0.1:9090/metrics | head -40

# --- Docker ---

# Build Docker image
docker-build name="my-service" tag="latest":
    docker build -t {{name}}:{{tag}} -f docker/Dockerfile .

# Start local development stack
stack-up:
    docker compose -f docker/local/docker-compose.yaml up -d

# Stop local development stack
stack-down:
    docker compose -f docker/local/docker-compose.yaml down

# Follow logs from local stack
stack-logs:
    docker compose -f docker/local/docker-compose.yaml logs -f

# Stop stack and remove all volumes (full reset)
stack-reset:
    docker compose -f docker/local/docker-compose.yaml down -v

# --- Dependencies ---

# Update all dependencies
update:
    cargo update

# Check for outdated dependencies
outdated:
    cargo outdated
