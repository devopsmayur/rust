#!/usr/bin/env bash
# Environment STARTUP script (runs every Verify run). Starts the app, waits until ready.
set -euo pipefail
./target/release/payments-service > /tmp/payments.log 2>&1 &
until curl -sf http://localhost:3000/health > /dev/null; do sleep 1; done
echo "payments-service is up"
