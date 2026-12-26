#!/usr/bin/env bash
set -euo pipefail
cargo tree --workspace
echo "Optional: cargo bloat --release --bin minimal-window"
