# Launch plan

| | |
| --- | --- |
| Start | 14 October 2026 |
| Beta target | 11 November 2026 |
| Team | One developer |
| Weekly time | 30–40 focused hours |
| Split | 70% product path, 20% reliability and security, 10% packaging and docs |

If connect, tunnel, sync, and recovery are not working on 27 October, drop accounts and the control plane. Ship the local-first beta.

## Week 1 — 14–20 October — prove the path

Build the desktop shell and the Rust agent. Save an SSH profile. Connect to a clean Ubuntu host. Verify the host key. Forward one HTTP port to `127.0.0.1` and read a response. Sample CPU, memory, disk, and network without blocking the window. Disconnect and confirm the listener is gone. Drop the network, restore it, and confirm tunnels return.

Day 3 gate (17 October): that vertical slice runs. If it does not, stop writing new protocol code and drive OpenSSH more directly.

Week gate: from the desktop, connect to a clean Linux machine, forward a port, read metrics, and disconnect with no orphaned listeners.

## Week 2 — 21–27 October — make remote work usable

Workspace create, start, stop, restart, status, remove. Compose on Linux. Memory and CPU limits from the file. One-way sync with progress, excludes, and resume. File list, get, and put under the workspace root. Service logs and per-service port checks. UI states for connection, transfer, and errors. Tests for a dropped link and an interrupted transfer.

Week gate: a developer creates a workspace, runs a real project, opens a forwarded port, syncs a change, and recovers from a dropped connection.

This gate decides accounts. Miss it, and week 3 does not start the Go service.

## Week 3 — 28 October–3 November — someone else can install it

If the gate passed: account create, device enroll, revoke, managed Postgres, backup restore drilled once.

Either way: workspace export/import, structured logs, diagnostic bundle, signed packages, install notes. Smoke-test the desktop OSes named in the support matrix. Write the rollback steps in the runbook before the first external install.

Week gate: an external tester installs the build, connects their own host, and uses a workspace without help.

## Week 4 — 4–11 November — release candidate

Cross-platform smoke tests and Linux integration tests. Benchmarks recorded with hardware, OS, RTT, file mix, and sample count. Sleep, wake, VPN drop, host reboot. Fix data-loss and auth bugs before any other polish. Publish install, troubleshooting, and privacy notes. Open a small cohort. Widen only after the acceptance list in [ACCEPTANCE.md](ACCEPTANCE.md) is checked.

Week gate: ship the beta if the list passes. Otherwise ship a labeled limited beta that states which checks failed.

## Day-one order

1. Tauri window and a Rust agent process on loopback.
2. SSH to a clean Ubuntu host with a verified host key.
3. Forward a test HTTP server to localhost and curl it.
4. Read host metrics off the UI thread.
5. Disconnect the network, reconnect, confirm tunnel recovery.
6. Write down the timings before building sync or accounts.

## Staffing reality

There is no second person for packaging, support, or a relay. The support matrix stays narrow so the inbox stays small. Unsupported hosts get a clear refusal, not a best-effort path.
