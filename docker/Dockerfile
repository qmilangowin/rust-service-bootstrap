# Build stage
FROM rust:1.85-bookworm AS builder

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy workspace files
COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/

# Build release binary
RUN cargo build --release -p app

# Runtime stage
FROM debian:12-slim

RUN addgroup --gid 1000 app \
    && adduser --uid 1000 --gid 1000 --disabled-password --home /app app

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

USER app
WORKDIR /app

COPY ./docker/entrypoint.sh .
COPY --from=builder /app/target/release/rust-service-bootstrap ./rust-service-bootstrap

ENTRYPOINT ["/app/entrypoint.sh"]
