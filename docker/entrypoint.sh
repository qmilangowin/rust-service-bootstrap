#!/bin/bash
set -euo pipefail

readonly APP="${APP:-/app/my-bootstrapped-app}"
readonly CONFIG="${CONFIG:-/secrets/config.yaml}"

export RUST_BACKTRACE=1

exec ${APP} "$@"
