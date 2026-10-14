#!/usr/bin/env bash
# Real-host smoke harness. Use a dedicated test workspace only.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WORKSPACE="${ANYSPACE_WORKSPACE:-invoxbill}"
LIFECYCLE=0
SYNC=0
DESTRUCTIVE=0

usage() {
  echo "Usage: $0 <workspace-name> [--lifecycle] [--sync] [--destructive]"
  echo "  Default: preflight diagnose + non-destructive ignored tests"
  exit 1
}

if [[ $# -ge 1 && "$1" != --* ]]; then
  WORKSPACE="$1"
  shift
fi

while [[ $# -gt 0 ]]; do
  case "$1" in
    --lifecycle) LIFECYCLE=1 ;;
    --sync) SYNC=1 ;;
    --destructive) DESTRUCTIVE=1; LIFECYCLE=1; SYNC=1 ;;
    -h|--help) usage ;;
    *) echo "Unknown option: $1"; usage ;;
  esac
  shift
done

if ! command -v jq >/dev/null 2>&1; then
  echo "fail: jq is required for smoke reports"
  exit 1
fi

TS="$(date -u +%Y%m%dT%H%M%SZ)"
REPORT_DIR="$ROOT/.smoke-reports"
mkdir -p "$REPORT_DIR"
REPORT="$REPORT_DIR/smoke-${WORKSPACE}-${TS}.json"

AGENT_VERSION="$(grep '^version = ' "$ROOT/Cargo.toml" | head -1 | sed 's/.*"\(.*\)".*/\1/')"
RUNNER_VERSION="$AGENT_VERSION"
GIT_COMMIT="$(git -C "$ROOT" rev-parse HEAD 2>/dev/null || echo unknown)"

results=()
status_overall="pass"

record() {
  local id="$1" result="$2" detail="${3:-}"
  results+=("$(jq -nc --arg id "$id" --arg result "$result" --arg detail "$detail" \
    '{id:$id,result:$result,detail:$detail}')")
  if [[ "$result" == "fail" ]]; then
    status_overall="fail"
  elif [[ "$result" == "inconclusive" && "$status_overall" == "pass" ]]; then
    status_overall="inconclusive"
  fi
}

echo "== Anyspace smoke: workspace=$WORKSPACE =="

# Prerequisites
for cmd in cargo ssh; do
  if command -v "$cmd" >/dev/null 2>&1; then
    record "prereq_$cmd" "pass" "found"
  else
    record "prereq_$cmd" "fail" "missing"
  fi
done

if [[ ! -f "$HOME/.anyspace/workspaces/${WORKSPACE}.yaml" ]]; then
  record "workspace_file" "fail" "missing ~/.anyspace/workspaces/${WORKSPACE}.yaml"
else
  record "workspace_file" "pass" "present"
fi

# Diagnose
DIAG_JSON="$REPORT_DIR/diagnose-${WORKSPACE}-${TS}.json"
AGENT_BIN="${ANYSPACE_AGENT_BIN:-}"
DIAG_CMD=()
if [[ -n "$AGENT_BIN" && -x "$AGENT_BIN" ]]; then
  DIAG_CMD=("$AGENT_BIN" diagnose "$WORKSPACE")
else
  DIAG_CMD=(cargo run -q -p anyspace-agent --manifest-path "$ROOT/apps/agent/Cargo.toml" -- diagnose "$WORKSPACE")
fi
if "${DIAG_CMD[@]}" >"$DIAG_JSON" 2>/dev/null; then
  if jq -e '.ok == true' "$DIAG_JSON" >/dev/null 2>&1; then
    record "diagnose" "pass" "all checks ok"
  else
    record "diagnose" "fail" "see $DIAG_JSON"
  fi
else
  record "diagnose" "inconclusive" "agent diagnose failed to run"
fi

RUN_INTEGRATION=0
if [[ -f "$HOME/.anyspace/workspaces/${WORKSPACE}.yaml" ]] && \
   [[ -f "$DIAG_JSON" ]] && jq -e '.ok == true' "$DIAG_JSON" >/dev/null 2>&1; then
  RUN_INTEGRATION=1
fi

if [[ "$RUN_INTEGRATION" -eq 1 ]]; then
  export ANYSPACE_INTEGRATION=1
  export ANYSPACE_WORKSPACE="$WORKSPACE"
  export ANYSPACE_SMOKE_LIFECYCLE="${LIFECYCLE}"
  export ANYSPACE_SMOKE_SYNC="${SYNC}"
  export ANYSPACE_SMOKE_DESTRUCTIVE="${DESTRUCTIVE}"
  cd "$ROOT"
  if cargo test -p anyspace-agent-core --test smoke_host -- --ignored 2>"$REPORT_DIR/test-${TS}.log"; then
    record "integration_smoke_host" "pass" "ignored tests"
  else
    record "integration_smoke_host" "fail" "see $REPORT_DIR/test-${TS}.log"
  fi
else
  record "integration_smoke_host" "inconclusive" "workspace or diagnose not ready"
fi

record "host_key_changed_manual" "skipped" "manual: corrupt known_hosts and confirm block"
record "sync_interrupt_resume_manual" "skipped" "manual: kill rsync mid-push; resume; see SYNC-RECOVERY.md"

if [[ "$LIFECYCLE" -eq 0 ]]; then
  record "lifecycle" "skipped" "pass --lifecycle to enable"
fi
if [[ "$SYNC" -eq 0 ]]; then
  record "sync_push" "skipped" "pass --sync to enable cancel probe"
fi

jq -nc \
  --arg ts "$TS" \
  --arg workspace "$WORKSPACE" \
  --arg commit "$GIT_COMMIT" \
  --arg agent_version "$AGENT_VERSION" \
  --arg runner_version "$RUNNER_VERSION" \
  --arg overall "$status_overall" \
  --argjson results "$(printf '%s\n' "${results[@]}" | jq -s '.')" \
  '{
    timestamp: $ts,
    workspace: $workspace,
    git_commit: $commit,
    agent_version: $agent_version,
    runner_version: $runner_version,
    overall: $overall,
    results: $results
  }' >"$REPORT"

echo "Report: $REPORT"
echo "Overall: $status_overall"

if [[ "$status_overall" == "fail" ]]; then
  exit 1
fi
if [[ "$status_overall" == "inconclusive" ]]; then
  exit 2
fi
exit 0
