# Acceptance

These checks are the release gate for 11 November 2026. A row counts only with a recorded run: date, hardware, OS, network, and result. “Works on my machine” is not a pass.

**RC prep (2026-10-14):** Automated harness and release binaries are ready (`./scripts/build-release.sh`, `./scripts/package-linux-desktop.sh`). Fill the Pass column after a dedicated-host run using [ACCEPTANCE-RUN.md](ACCEPTANCE-RUN.md) and `.smoke-reports/smoke-*.json`.

## Core connectivity

| Check | Requirement | Pass |
| --- | --- | --- |
| Connect and disconnect against a fresh Ubuntu host listed in the support matrix | FR-CON-01, FR-CON-06 | Listener sockets owned by the agent are gone after disconnect — record smoke report + date |
| Unknown host key requires a choice; a changed key aborts | FR-CON-03 | Session does not start until the user accepts |
| Tunnel open and close | FR-TUN-01, FR-TUN-02 | Local curl hits the remote test server; close leaves nothing on the port |
| Transient network loss | FR-CON-04, FR-CON-05 | State moves to `offline`, then `connected`, without restarting the desktop |
| Stale telemetry | FR-TEL-02 | UI shows unavailable, not zero, when SSH is down |

## Performance

Record p50 and p95. Reference conditions are in [PERFORMANCE.md](PERFORMANCE.md).

| Check | Requirement | Pass |
| --- | --- | --- |
| Dashboard freshness | NFR-PERF-01 | Samples on screen are ≤ 2 s old on the reference path |
| SSH setup | NFR-PERF-02 | p50 under 3 s to a known host with keys loaded |
| Transfer versus tunnels | NFR-PERF-03, FR-FILE-02 | During a large sync, a request through the forward still completes; the window scrolls and accepts clicks |
| Reconnect | NFR-AVL-02 | Tunnels back within 5 s of the path returning, on the reference path |

## Data integrity

| Check | Requirement | Pass |
| --- | --- | --- |
| Interrupted upload | FR-SYNC-03 | Destination has no half-written file presented as complete; retry finishes and hashes match |
| Dry-run | FR-SYNC-04 | With `delete: true`, preview lists removals and nothing is deleted before confirm |
| Default excludes | FR-SYNC-05 | `.env` and `.git` are absent on the host after a push that contains them locally |
| Remote newer | FR-SYNC-07 | That path pauses and is named; other paths still send |
| Empty local directory | FR-SYNC-04 | With `delete: false`, remote files remain |

## Security

| Check | Requirement | Pass |
| --- | --- | --- |
| Bind address | FR-TUN-03, NFR-SEC-01 | Forward listens on 127.0.0.1 only |
| Allowlist | NFR-SEC-01 | A crafted operation name outside the spec is rejected by the agent and the runner |
| Path escape | FR-FILE-01 | `../` and symlink escapes fail with `outside_root` |
| Log redaction | NFR-SEC-02, FR-CFG-02 | Exported config and logs contain no private key bytes and no raw env values |
| Template denylist | FR-SAFE-01 | InvoxBill start refuses the production database hash and the production Kafka group hash |

## Operations

| Check | Requirement | Pass |
| --- | --- | --- |
| Install from the docs | NFR-OPS-01 | A tester who did not build the app reaches a connected workspace |
| Packaged desktop | NFR-SEC-04 | Each OS marked supported in the support matrix installs the signed build |
| Control-plane restore | NFR-AVL-04 | Only if accounts shipped: a backup restores account and device rows in a drill |
| Update rollback | NFR-SEC-04 | A bad build is replaced using the runbook without a private debug session |
| Control plane dark | NFR-AVL-01 | With the API stopped, an existing workspace still connects, forwards, and syncs |

## Minimum real project

One acceptance run uses a multi-service Compose project, not only the HTTP echo server. The InvoxBill template qualifies if the production-data refusal is in force and sync excludes `.env`. The run records cold start time. A ten-minute cold start is acceptable for that template and is shown as progress, not as a hung start.

## Limited beta

If any security or data-integrity row fails, do not widen access. A limited beta may ship with a failed performance row only when the release notes name the measured number and the support matrix narrows to the path that was tested.
