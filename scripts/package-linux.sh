#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
cargo build --release -p anyspace-agent -p anyspace-runner
echo "Built:"
echo "  target/release/anyspace-agent"
echo "  target/release/anyspace-runner"
if command -v npm >/dev/null; then
  (cd apps/desktop && npm install && npm run build)
  echo "  apps/desktop/dist"
fi
