#!/usr/bin/env bash
set -euo pipefail

VERSION="${ANYSPACE_RUNNER_VERSION:-0.1.0}"
INSTALL_DIR="${ANYSPACE_RUNNER_INSTALL:-$HOME/.local/bin}"
BINARY_SRC="${1:-}"

if [[ -z "$BINARY_SRC" ]]; then
  echo "Usage: install-runner.sh /path/to/anyspace-runner"
  echo "Build first: cargo build --release -p anyspace-runner"
  exit 1
fi

mkdir -p "$INSTALL_DIR"
install -m 0755 "$BINARY_SRC" "$INSTALL_DIR/anyspace-runner"
echo "Installed anyspace-runner $VERSION to $INSTALL_DIR/anyspace-runner"
echo "Ensure $INSTALL_DIR is on PATH for SSH non-interactive sessions."
