#!/bin/sh
# Cloud Run contract (SPEC-030): listen on 0.0.0.0:$PORT (fallback 8080).
# The framework reads SERVER_HOST/SERVER_PORT (installed docs,
# deployment.md); Cloud Run injects PORT, so map it here.
set -e
export SERVER_HOST="${SERVER_HOST:-0.0.0.0}"
export SERVER_PORT="${SERVER_PORT:-${PORT:-8080}}"
exec "$@"
