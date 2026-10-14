#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
cargo build --release -p anyspace-agent -p anyspace-runner --target-dir "$TARGET_DIR"
echo "Release binaries:"
echo "  $TARGET_DIR/release/anyspace-agent"
echo "  $TARGET_DIR/release/anyspace-runner"
echo "Smoke: ANYSPACE_AGENT_BIN=$TARGET_DIR/release/anyspace-agent ./scripts/smoke-real-host.sh <workspace>"
