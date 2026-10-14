# Anyspace

Anyspace is a bring-your-own-server workspace controller. The desktop app stays a client. A local agent holds the workspace record, opens SSH tunnels, syncs files, and asks the remote Linux host for status. The customer brings Ubuntu, Docker, and SSH, or an existing VPN that already reaches that host. Anyspace brings the control plane on the laptop.

This repository holds the locked launch set. Code follows these documents. The public beta target is **11 November 2026**, four weeks from 14 October 2026, built by one developer.

## Locked decision

Launch a local-first remote workspace manager. Connectivity for this release is OpenSSH, including SSH over a VPN the user already runs. The desktop UI is cross-platform. Workspace execution is Linux plus Docker Compose. Telemetry and one-way file sync have to stay responsive when the network blips. A small cloud control plane is optional for accounts and is not required to keep an existing SSH session working.

The success test: a new developer installs the app, connects to their own machine, runs a real project, uses its services on localhost, and recovers from a network interruption without losing work.

## Document map

| Document | What it decides |
| --- | --- |
| [docs/SRS.md](docs/SRS.md) | Requirements the beta must meet |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Components, boundaries, and data path |
| [docs/TECH-STACK.md](docs/TECH-STACK.md) | Exact technologies and the ones ruled out |
| [docs/WORKSPACE-SPEC.md](docs/WORKSPACE-SPEC.md) | Workspace file, operations, and state machines |
| [docs/SCOPE.md](docs/SCOPE.md) | What ships, what waits, what is out |
| [docs/LAUNCH-PLAN.md](docs/LAUNCH-PLAN.md) | Four-week critical path and week gates |
| [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md) | Release gates and how to measure them |
| [docs/PERFORMANCE.md](docs/PERFORMANCE.md) | Latency, sync, and availability targets |
| [docs/SECURITY.md](docs/SECURITY.md) | Security requirements for the beta |
| [docs/THREAT-MODEL.md](docs/THREAT-MODEL.md) | Assets, actors, and abuse cases |
| [docs/SUPPORT-MATRIX.md](docs/SUPPORT-MATRIX.md) | Supported hosts, clients, and refusals |
| [docs/RELEASE-RUNBOOK.md](docs/RELEASE-RUNBOOK.md) | Package, sign, ship, roll back |
| [docs/INSTALL.md](docs/INSTALL.md) | Clean-VM install and first workspace |
| [docs/UX-CHECKLIST.md](docs/UX-CHECKLIST.md) | Beta UX and agent feature checklist |
| [docs/RELEASE-CANDIDATE.md](docs/RELEASE-CANDIDATE.md) | RC gate and smoke harness |
| [docs/REAL-HOST-GATE.md](docs/REAL-HOST-GATE.md) | P0 checklist on a dedicated test host |
| [docs/ACCEPTANCE-RUN.md](docs/ACCEPTANCE-RUN.md) | Template for recording acceptance runs |

## Repo arrangement

```
apps/
  desktop/            Tauri 2 + React + TypeScript (loopback UI)
  agent/              Local HTTP + MCP stdio adapter
crates/
  agent-core/         Single operation dispatcher
  connection-ssh/     OpenSSH sessions and tunnels
  telemetry/          Resource samples
  file-transfer/      One-way sync planning
  workspace-client/   Runner protocol and reconcile
  extensions/         MCP adapter and client presets
  config/             Schema, operations, protocol
runner/               Linux allowlisted binary
docs/
```

## Develop

```bash
cargo run -p anyspace-agent
cd apps/desktop && npm install && npm run dev
```

Agent listens on `127.0.0.1:9477`. See [docs/COMPLEXITY.md](docs/COMPLEXITY.md) for algorithm and sync contracts.

Before widening the beta, complete [docs/REAL-HOST-GATE.md](docs/REAL-HOST-GATE.md) on a clean Linux host.

```bash
./scripts/build-release.sh
ANYSPACE_AGENT_BIN=$PWD/target/release/anyspace-agent ./scripts/smoke-real-host.sh invoxbill --destructive
scripts/install-runner.sh target/release/anyspace-runner
./scripts/package-linux-desktop.sh && cd apps/desktop && npm run tauri build
```

Record passes in [docs/ACCEPTANCE-RUN.md](docs/ACCEPTANCE-RUN.md).

Release decision: [docs/RELEASE-CANDIDATE.md](docs/RELEASE-CANDIDATE.md).

The local agent is a Rust process. The desktop talks to it on loopback. Remote work goes through OpenSSH to a Linux runner. There is one control-plane API, and only if accounts stay in the beta.

## Time rule

About 30–40 focused hours a week. Spend about 70% on the path from install to a running workspace, 20% on reliability and security, and 10% on packaging and docs. If connect and sync are not solid at the end of week 2, ship a local-first free beta and leave accounts and billing out.
