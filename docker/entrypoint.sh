#!/bin/bash
set -euo pipefail

readonly APP="${APP:-/app/rust-service-bootstrap}"
readonly CONFIG="${CONFIG:-/secrets/config.yaml}"

export RUST_BACKTRACE=1

exec ${APP} --config "${CONFIG}" "$@"
