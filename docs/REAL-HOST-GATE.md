# Real-host release gate

Run this checklist on a **clean supported Linux host** before widening the beta. Fake-docker unit tests are necessary but not sufficient.

## P0

| Check | How | Pass |
| --- | --- | --- |
| Fresh-host onboarding | `scripts/install-runner.sh` on the host; copy `examples/invoxbill.workspace.yaml` to `~/.anyspace/workspaces/`; `cargo run -p anyspace-agent -- diagnose <name>` | All diagnose checks green |
| Host-key security | Connect once; reject changed key by editing `known_hosts`; trust only via UI with host:port shown | Unknown waits; changed blocks |
| Runner failure recovery | Kill `anyspace-runner` during `workspace.start`; retry status | Observed `unknown`, then reconciles from `compose ps` |
| Workspace lifecycle | Start, status, logs, stop, start again | Observed matches Compose |
| Tunnel cleanup | Open forward, disconnect, `ss -ltn \| grep <local_port>` | No listener |
| Sync integrity | Preview (no writes), push, interrupt push, cancel, resume; delete stays off | No remote delete without confirm |

## P1

| Check | How | Pass |
| --- | --- | --- |
| Telemetry | Stop runner or block sample; UI shows `unavailable` | Never shows 0% as fake idle |
| Resource limits | Send oversized protocol frame; tail huge logs | `denied` / bounded response |
| Clean install | Follow README Develop + install script on fresh VM | End-to-end without manual hacks |

## Commands

```bash
./scripts/build-release.sh
ANYSPACE_AGENT_BIN=$PWD/target/release/anyspace-agent ./scripts/smoke-real-host.sh invoxbill
ANYSPACE_AGENT_BIN=$PWD/target/release/anyspace-agent ./scripts/smoke-real-host.sh invoxbill --destructive   # lifecycle + sync probes
```

Prerequisites on the gate machine: `~/.anyspace/workspaces/<name>.yaml`, SSH access, runner installed on the host. Without the workspace file, smoke reports `workspace_file` **fail** (expected until the dedicated test workspace exists).

See [RELEASE-CANDIDATE.md](RELEASE-CANDIDATE.md) for the RC decision. Manual-only rows (host-key changed, rsync interrupt/resume) stay documented in the smoke report as `skipped`.

See [SYNC-RECOVERY.md](SYNC-RECOVERY.md) for interrupted sync and unreachable hosts.
