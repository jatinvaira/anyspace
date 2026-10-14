# Architecture

Status: locked 14 October 2026.

Anyspace splits a small control path from the data path. The control path decides who may talk to which host and which workspace file applies. The data path is SSH: file bytes, tunnels, logs, and runtime commands. Those bytes do not pass through an Anyspace API server.

```
Desktop (Tauri + React)
        │ loopback
        ▼
Local agent (Rust, Tokio)
        │ OpenSSH
        ▼
Linux host
  runner (allowlisted operations)
  Docker Compose workspace
  loopback service ports
        ▲
        └── SSH local forwards back to 127.0.0.1 on the laptop
```

An optional Go control plane stores accounts and device records. It is not on the path of an existing tunnel.

## Components

### Desktop

Tauri 2 hosts a React UI. The window renders connection state, telemetry, transfer progress, logs, and workspace actions. It does not open SSH itself and it does not scan the tree. Native commands are scoped to the agent API. The UI treats agent events as the source of truth and reconciles on reconnect.

### Local agent

A background Rust process, supervised by the desktop and able to outlive a window reload. Responsibilities:

- Load and validate workspace files.
- Own SSH sessions, host-key decisions, and forwards.
- Schedule telemetry off the UI thread.
- Run incremental sync and SFTP within the workspace root.
- Issue allowlisted runner operations and record observed state.
- Emit events for state changes. Periodic reconcile covers a missed event.
- Persist enough local state to restore tunnels after the control plane is unreachable.

One SSH session is reserved for interactive control and tunnels. Bulk sync uses another session or channel so a large push cannot stall forwards.

### Linux runner

A small program or script on the host, invoked over SSH, with a fixed set of subcommands. It talks to Docker Compose for one workspace directory. It returns JSON status. It does not open a listening port of its own. The SSH session is the only door in.

Per-service process supervision inside a single custom container is a later runtime. The beta supervisor is Compose: each service has a name, a port, a log stream, and a restart action. The InvoxBill template may still boot from its existing entrypoint, wrapped so Compose is the lifecycle boundary the agent understands.

### Control plane

The same Go binary on stateless replicas, plus managed PostgreSQL, deployed only if week 2’s gate passes. Modules inside the binary: identity, devices, workspace metadata backup, audit. Replicas share no memory. Adding a replica is how the account API grows. There is no separate worker fleet, no Redis, and no queue.

Capacity this shape is built to hold, with one replica of spare so a restart does not drop the cohort:

- 1,000,000 accounts
- 100,000 active desktops, each holding one account session

A load balancer spreads HTTPS and server-sent events across replicas. Each replica listens on Postgres `NOTIFY` and pushes only to the clients connected to it, so a device revoke or backup update reaches every active desktop without a second store. Actions stay ordinary HTTPS calls. SSH telemetry does not go through SSE. The agent already has that stream locally.

Postgres keeps a standby and a connection pooler in front of it. Account rows at one million are a small table. The pooler is what keeps replica count from exhausting database connections. Backups and a restore drill are required before the first external account, and again before the account count is allowed to climb.

## Three axes

One screen can show all three. One subsystem owns each.

| Axis | Beta implementation | Owner |
| --- | --- | --- |
| Connection | SSH profile: user, host, port, key, jump host | `connection-ssh` |
| Source | Local directory path | `config` + `file-transfer` |
| Runtime | Compose template, memory, CPUs, ports | `workspace-client` |

GitHub as a source, Tailscale as a named network, and “start a VM then SSH” are later connection or source kinds. The workspace schema reserves `kind` so those arrive as new variants, not new apps.

## State

Connection: `connecting` → `connected` → `offline` | `failed`. `offline` means the session dropped and backoff is running. `failed` means the agent stopped trying until the user acts (bad key, refused host key, auth failure).

Workspace: desired `running` or `stopped`. Observed `starting`, `running`, `stopped`, `unhealthy`, `unknown`. A timed-out start stays `unknown` until a status call lands. The UI does not mark it stopped on timeout alone.

Sync path: `idle`, `scanning`, `transferring`, `paused`, `failed`. Pause is per path when the remote file is newer.

## Failure behavior

| Failure | What keeps working |
| --- | --- |
| One account-API replica restarts | Other replicas keep the sessions. Clients of the restarted replica reconnect to a live one. SSH, tunnels, sync, and local telemetry never depended on it |
| Control plane unreachable | Saved workspaces, SSH, tunnels, sync, local telemetry |
| Laptop sleeps and wakes | Agent reconnects, rebuilds forwards, reconciles runtime status |
| Path drops mid-transfer | Completed files stay. The next sync resumes or restarts the open file from a verified size |
| Host reboots | Agent reports offline, then reconciles Compose after SSH returns |
| Runner missing | Connection can still succeed. Workspace actions fail with a named error. Tunnels to ports that exist still come up |

Commands carry an idempotency key. The runner treats a repeated start of an already-running project as success and returns the observed state.

## Security boundary

The desktop cannot pass a raw shell string. The agent accepts operation names and typed arguments. The runner accepts the same set. Paths are checked so file and sync operations stay under the workspace directory. Details are in [SECURITY.md](SECURITY.md) and [THREAT-MODEL.md](THREAT-MODEL.md).

## Repository arrangement

```
apps/desktop/           UI and Tauri shell
apps/control-plane/     Go API, optional for beta
crates/agent-core/      Process lifecycle, event bus, persistence
crates/connection-ssh/  OpenSSH lifecycle and forwards
crates/telemetry/       Sample parse and stale detection
crates/file-transfer/   Incremental push, SFTP, resume
crates/workspace-client/ Runner client and state reconcile
crates/config/          Schema, migration, import/export
runner/                 Linux-side allowlisted binary
deploy/                 Control-plane deploy and database notes
docs/                   This set
```

Shared types for operations live in `crates/config` and are mirrored by a small Go package only when the control plane exists. The runner speaks the same JSON.

## What this architecture refuses

Kubernetes, a message bus, a custom tunnel protocol, a userspace VPN, and a remote desktop stream are outside the beta process model. Adding any of them means a new architecture review, not a patch on the runner.
