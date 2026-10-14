# Release candidate gate

Freeze features until this gate passes on a **dedicated test workspace** on a clean Linux VM. Skipped tests because the host was unavailable are **not** a pass.

## Criteria

- All P0 real-host checks pass via `./scripts/smoke-real-host.sh <workspace> --destructive`
- No open critical or high security defects
- Sync interrupt and resume demonstrated (manual row in smoke report + [SYNC-RECOVERY.md](SYNC-RECOVERY.md))
- [install-runner.sh](../scripts/install-runner.sh) and [examples/](../examples/) work on a clean VM
- Release binaries (`cargo build --release`) tested separately from dev builds
- Smoke JSON report records commit, agent version, runner version, and timestamp

## Commands

```bash
# Non-destructive (preflight + connectivity tests)
./scripts/smoke-real-host.sh invoxbill

# Full P0 including lifecycle and sync probes
./scripts/smoke-real-host.sh invoxbill --destructive

# Release agent binary (not `cargo run`)
ANYSPACE_AGENT_BIN=target/release/anyspace-agent ./scripts/smoke-real-host.sh invoxbill
```

Reports land in `.smoke-reports/`. The harness does not print private keys or credential-bearing command lines.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | pass |
| 1 | fail |
| 2 | inconclusive (host unavailable or diagnose could not run) |

A failed or inconclusive P0 blocks the release candidate.
