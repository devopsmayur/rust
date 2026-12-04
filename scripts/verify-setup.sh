#!/usr/bin/env bash
# Environment SETUP script (runs once when the Verify environment is prepared).
set -euo pipefail
cargo build --release
