# Technology choices

Status: locked 14 October 2026 for a solo developer and a four-week beta.

| Layer | Choice | Reason |
| --- | --- | --- |
| Desktop shell | Tauri 2 | Native window and updater without shipping a second browser runtime |
| UI | React, TypeScript, Vite | Fast interface work inside Tauri |
| Components | Tailwind CSS and in-repo Aceternity-style kit | Dense panels, motion on shell chrome only; no shadcn |
| Local agent | Rust, Tokio | Async SSH, process supervision, and transfer without blocking the UI |
| SSH | Operating-system OpenSSH client | Session, jump host, and forwards already exist and are audited |
| Remote exec | Allowlisted runner over `ssh` | Typed operations, no second remote protocol |
| File transfer | SFTP for browse and single files; rsync over SSH for tree sync | Incremental, resumable, and already fast on large trees |
| Runtime | Docker Compose on Linux | One project per workspace, real service names, logs, and limits |
| Control plane | Go 1.23+ and `net/http` | One stateless binary, many replicas. Chosen because this repo has no API yet |
| Database | Managed PostgreSQL 16 with a standby and a connection pooler | Accounts and audit only. The pooler caps connections while replicas scale |
| Live account events | Server-sent events fed by Postgres `NOTIFY` | One-way push for device and backup status on every replica, with no second store |
| Packaging | Tauri bundler, signed artifacts | Installable beta builds |
| Hosting | Load balancer, N replicas of the same binary, managed Postgres | Sized for 1,000,000 accounts and 100,000 concurrent account sessions, plus one spare replica |

Go is the control plane because Anyspace has no existing API to preserve. A rewrite toward NestJS is not planned. If accounts drop out at the week-2 gate, the Go service is not started in the beta at all.

## Pinned behavior of the libraries

- Tokio is the only async runtime in the agent.
- SSH is spawned as the `ssh` binary on `PATH`, with a controlled argument list. Anyspace does not reimplement the SSH protocol in this beta.
- rsync is invoked with an explicit exclude file generated from the workspace. `--delete` is passed only after a confirmed dry-run when `sync.delete` is true.
- Compose v2 is required (`docker compose`). The runner refuses the Python v1 `docker-compose` binary.

## Ruled out of this release

| Technology | Why it waits |
| --- | --- |
| Kubernetes | Operational load with no beta feature that needs it |
| Redis, Kafka, NATS | Account events are infrequent. Postgres `NOTIFY` already wakes every replica |
| Custom binary transport or sync protocol | SSH, SFTP, and rsync already move the bytes |
| WireGuard or a private VPN mesh inside Anyspace | Users who need a private path bring their own VPN and then use SSH |
| ICE, STUN, TURN, and a relay fleet | NAT traversal is a later product. The beta requires a reachable SSH endpoint |
| Cloudflare Durable Objects | The account API does not need a coordination runtime yet |
| Electron | Heavier runtime for the same UI |
| A second control-plane language | One API only |

Rust on the agent and Go on the control plane is two languages. That split stays acceptable because the control plane is small and optional. The agent, runner protocol, and desktop are the critical path. The runner is Rust as well, so the host binary shares the operation types.

## Desktop platforms

Build the UI for Linux first, then macOS and Windows from the same Tauri project. The remote side of the beta is Linux only. A Windows or macOS machine is a client, not a workspace host. See [SUPPORT-MATRIX.md](SUPPORT-MATRIX.md).

## Credentials

OS keychain for any control-plane token. SSH private keys stay where OpenSSH already reads them. Workspace files store paths and public identifiers only.
