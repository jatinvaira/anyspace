#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
"$ROOT/scripts/build-release.sh"
TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
BIN_DIR="$ROOT/apps/desktop/src-tauri/binaries"
mkdir -p "$BIN_DIR"
cp "$TARGET_DIR/release/anyspace-agent" "$BIN_DIR/anyspace-agent-x86_64-unknown-linux-gnu"
chmod +x "$BIN_DIR/anyspace-agent-x86_64-unknown-linux-gnu"
sha256sum "$BIN_DIR/anyspace-agent-x86_64-unknown-linux-gnu" > "$BIN_DIR/SHA256SUMS"
echo "Copied agent sidecar to $BIN_DIR"
echo "Run: cd apps/desktop && npm run tauri build"
echo "Sign bundles per docs/RELEASE-RUNBOOK.md (keys not in repo)."
