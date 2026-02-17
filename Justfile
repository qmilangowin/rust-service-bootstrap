# List all available recipes
default:
    @just --list

# --- Pre-commit ---

# Install pre-commit hooks
install-precommit:
    pre-commit install
    pre-commit install --hook-type pre-push

# Run pre-commit on all files
precommit:
    pre-commit run --all-files

# Run pre-commit on staged files only
precommit-staged:
    pre-commit run

# Update pre-commit hooks to latest versions
precommit-update:
    pre-commit autoupdate

# Uninstall pre-commit hooks
precommit-uninstall:
    pre-commit uninstall
    pre-commit uninstall --hook-type pre-push

# --- Build ---

# Build the project
build:
    cargo build

# Build in release mode
build-release:
    cargo build --release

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
    cargo fmt --check

# Run clippy linter
clippy:
    cargo ci-clippy

# Run tests
test:
    cargo test --all

# Run tests with output
test-verbose:
    cargo test --all -- --nocapture

# Run what CI runs: format check, clippy, test
ci: fmt-check clippy test
    @echo "✓ All checks passed!"

# --- Run ---

# Run the application (uses local config by default)
run *ARGS:
    cargo run -- --config docker/local/config.yaml {{ARGS}}

# Run with local config
run-local:
    cargo run -- --config docker/local/config.yaml --log-level info

# --- Observability ---

# Check health endpoint
health:
    curl -s http://127.0.0.1:8080/health && echo " OK"

# Fetch Prometheus metrics
metrics:
    curl -s http://127.0.0.1:9090/metrics

# --- Docker ---

# Build Docker image
docker-build tag="latest":
    docker build -t rust-service-bootstrap:{{tag}} -f docker/Dockerfile .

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
