# Anyspace

**A local-first, bring-your-own-server remote workspace controller for Windows and Linux.**

Anyspace turns any Linux machine you already have SSH access to into a managed remote development environment—without cloud lock-in, vendor agents, or proprietary VPNs. You run the desktop app and local control agent on your Windows or Linux workstation; Anyspace handles host-key verification, SSH port forwarding, one-way file sync, remote project execution, and live telemetry over standard OpenSSH.

---

## Key Capabilities

- **Any Project Type**: Auto-detects and runs **Docker Compose**, **Node.js / TypeScript**, **Python**, **Rust (Cargo)**, **Go**, **Makefile**, and **Static / Custom** projects.
- **Cross-Platform Client (Windows & Linux)**:
  - Native Tauri 2 + React desktop app with automatic sidecar agent lifecycle.
  - Cross-platform home/path resolution (`HOME` on Linux, `USERPROFILE` on Windows) and Windows drive-letter workspace validation.
  - Automatic `rsync` on Linux and `tar`-over-`ssh` fallback on Windows OpenSSH when `rsync` is not installed.
- **Local-First Control Plane**: All state, workspace configs, host keys, and vault secrets live under `~/.anyspace` (`%USERPROFILE%\.anyspace` on Windows). No external cloud account is required.
- **Resilient SSH & Tunneling**: Managed OpenSSH sessions with automatic reconnect, jittered backoff, tunnel restoration, and real-time SSE (`/events`) updates to the UI.
- **Allowlisted Remote Runner**: A minimal, single-purpose Rust binary (`anyspace-runner`) on the Linux host speaking a length-prefixed JSON protocol over `stdin`/`stdout`—no open remote daemon ports required.
- **Resource Catalog & MCP Support**: Built-in vault-backed catalog (`anyspace-catalog`) for storages, S3, SSH keys, Git, cloud credentials, cron schedules, and an MCP stdio/HTTP adapter for AI coding assistants.

---

## System Architecture

Anyspace separates the **untrusted/interactive UI**, the **local control plane**, and the **remote execution boundary**:

```mermaid
flowchart TB
    subgraph Client["Workstation (Windows 10/11 or Linux)"]
        UI["Desktop App (Tauri 2 + React + TS)"]
        MCP["MCP Clients (Cursor / Claude / CLI)"]
        Agent["anyspace-agent (127.0.0.1:9477)<br/>Axum HTTP + SSE + Dispatcher"]
        Vault["Local Store (~/.anyspace)<br/>workspaces/*.yaml, known_hosts, secrets/"]
        SSH["OpenSSH Client<br/>ssh / scp / rsync / tar-over-ssh"]

        UI <-->|"HTTP + SSE (/events)"| Agent
        MCP <-->|"HTTP / stdio JSON"| Agent
        Agent <--> Vault
        Agent --> SSH
    end

    subgraph Remote["Remote Linux Host (Ubuntu / Debian / RHEL)"]
        SSHD["sshd (Port 22)"]
        Runner["anyspace-runner<br/>(Allowlisted Framed-JSON over stdio)"]
        Compose["Docker Compose Runtime"]
        Proc["Process Runtime<br/>(.anyspace.pid / .anyspace.log)"]
        Sys["Host Telemetry & Port Probes"]

        SSHD -->|"exec anyspace-runner"| Runner
        Runner --> Compose
        Runner --> Proc
        Runner --> Sys
    end

    SSH <-->|"Encrypted SSH + Local Port Forwards (-L)"| SSHD
```

### Design Principles

1. **Loopback-Only Control Plane**: `anyspace-agent` binds strictly to `127.0.0.1:9477`. The Tauri desktop window is a thin client over HTTP and Server-Sent Events (`/events`).
2. **No Remote Daemon Port**: `anyspace-runner` is invoked on demand over SSH (`ssh ... anyspace-runner`) using length-prefixed JSON frames (`PROTOCOL_VERSION = 1`).
3. **Explicit Host-Key Trust**: Connections enforce `StrictHostKeyChecking=yes` against Anyspace's isolated `known_hosts` file and block if a host key changes (`host_key_changed`).
4. **Desired vs. Observed Reconciliation**: The agent tracks desired workspace state (`Running` / `Stopped`) and reconciles against actual host observations (`running`, `stopped`, `unknown`, `unhealthy`).

---

## Workspace Lifecycle & Data Flow

```mermaid
sequenceDiagram
    autonumber
    actor Dev as Developer (Windows/Linux)
    participant UI as Desktop UI
    participant Agent as anyspace-agent
    participant SSH as OpenSSH / Sync
    participant Runner as anyspace-runner (Linux)

    Dev->>UI: Select local folder & click "Auto-Detect"
    UI->>Agent: POST /projects/detect
    Agent-->>UI: Runtime kind, startCmd, ports, excludes
    Dev->>UI: Create Workspace
    UI->>Agent: POST /workspaces (validated YAML saved)

    Dev->>UI: Run Diagnostics / Connect
    Agent->>SSH: ssh-keyscan & host_is_trusted check
    SSH-->>Agent: Host key verified
    Agent->>SSH: Start SSH session & port tunnels (-L)

    Dev->>UI: Sync Push
    Agent->>SSH: rsync (or tar-over-ssh on Windows)
    SSH-->>Agent: Stream progress -> SSE SyncProgress
    Agent-->>UI: Live sync progress events

    Dev->>UI: Start Workspace
    Agent->>Runner: Framed Request (workspace.start + runtime)
    Runner-->>Agent: Framed Response (observed: running)
    Agent-->>UI: SSE WorkspaceObserved -> StatusBar & RuntimePanel
```

---

## Runtime & Project Type Support

Anyspace inspects local project directories via `anyspace_config::detect_project` and dispatches the matching execution strategy on the remote host:

| Project Type | Auto-Detected Markers | Runtime Kind | Default Excludes |
| --- | --- | --- | --- |
| **Docker Compose** | `compose.yaml`, `compose.yml`, `docker-compose.yml` (root or `compose/`) | `compose` | `.git`, `.env` (+ `node_modules` / `target` if present) |
| **Node.js / TypeScript** | `package.json` (`dev` / `start` scripts, Vite/Node port detection) | `process` | `.git`, `.env`, `node_modules`, `dist`, `.next` |
| **Rust (Cargo)** | `Cargo.toml` | `process` | `.git`, `.env`, `target` |
| **Python** | `pyproject.toml`, `requirements.txt`, `manage.py`, `main.py` | `process` | `.git`, `.env`, `.venv`, `venv`, `__pycache__`, `.pytest_cache` |
| **Go** | `go.mod` | `process` | `.git`, `.env`, `bin` |
| **Makefile** | `Makefile` | `process` | `.git`, `.env` |
| **Static / Generic** | `index.html` or arbitrary directory | `process` / `static` | `.git`, `.env` |

---

## Crate & Component Architecture

```mermaid
flowchart LR
    Desktop["apps/desktop<br/>(Tauri 2 + React + Tailwind)"] --> AgentApp["apps/agent<br/>(Axum HTTP/SSE + MCP stdio)"]
    AgentApp --> AgentCore["crates/agent-core<br/>(Dispatcher, Reconcile, Sync, Diagnose)"]
    AgentApp --> Catalog["crates/catalog<br/>(Vault, Connectors, Scheduler, ACL)"]
    AgentApp --> Extensions["crates/extensions<br/>(MCP Adapter & Presets)"]

    AgentCore --> ConnSSH["crates/connection-ssh<br/>(Profiles, Sessions, Tunnels, Host Keys)"]
    AgentCore --> FileTransfer["crates/file-transfer<br/>(Sync Planner & Exclude Matcher)"]
    AgentCore --> Telemetry["crates/telemetry<br/>(RingBuffer & Staleness)"]
    AgentCore --> WsClient["crates/workspace-client<br/>(Framed Runner Client & Reconcile)"]
    AgentCore --> Config["crates/config<br/>(Schema, Paths, Project Detect, Protocol)"]

    Runner["runner<br/>(anyspace-runner)"] --> Config
```

### Repository Layout

| Path | Description |
| --- | --- |
| `apps/desktop/` | Tauri 2 + React + TypeScript desktop client (`src/` UI, `src-tauri/` Rust host & sidecar spawner) |
| `apps/agent/` | Local HTTP/SSE server (`127.0.0.1:9477`) and MCP stdio entrypoint |
| `crates/config/` | Cross-platform paths, workspace YAML schema, project auto-detection, and framed protocol types |
| `crates/agent-core/` | Central operation dispatcher, SSH reconnect loop, `rsync`/`tar` sync, and preflight diagnostics |
| `crates/connection-ssh/` | OpenSSH session management, local port-forwarding (`-L`), `scp` transfers, and `known_hosts` checks |
| `crates/workspace-client/` | Framed runner client and desired/observed state reconciliation |
| `crates/file-transfer/` | Deterministic one-way sync planning and exclude pattern matching |
| `crates/telemetry/` | Bounded ring buffer and staleness detection for host metrics |
| `crates/catalog/` | Vault-backed resource catalog (S3, SSH, Git, AWS, Cloudflare, LLM, Email, Cron, ACLs) |
| `crates/extensions/` | MCP tool catalog and Cursor/Claude preset generators |
| `runner/` | Allowlisted remote Linux binary (`compose`, `process`, `static`, telemetry, and port health checks) |
| `scripts/` | Build, smoke-test, runner installation, and Linux/Windows desktop packaging scripts |
| `docs/` | Architecture, SRS, security threat model, acceptance criteria, and release runbooks |

---

## State Reconciliation & Failure Handling

```mermaid
stateDiagram-v2
    [*] --> Stopped
    Stopped --> Running: workspace.start (ok)
    Stopped --> Unknown: runner unreachable / error
    Running --> Stopped: workspace.stop (ok)
    Running --> Unknown: SSH drop / runner killed
    Unknown --> Running: reconcile from compose ps or .anyspace.pid
    Unknown --> Stopped: reconcile confirms stopped
```

- **Sync Safety**: `.git` and `.env` are forcibly excluded from sync. Remote `--delete` is disabled by default and requires explicit confirmation.
- **Tunnel Cleanup & Recovery**: Forwarded local ports are tracked per session, torn down on disconnect, and automatically re-established with jittered backoff after network drops.
- **Secret Isolation**: Catalog credentials are stored in `~/.anyspace/secrets/` (mode `0600` on Unix) and exposed to APIs/UI only as redacted `secret://<uuid>` references.

---

## Getting Started

### Prerequisites

- **Workstation (Windows or Linux)**:
  - Rust toolchain (`cargo`, `rustc`)
  - Node.js 20+ & `npm` (for building the desktop UI)
  - OpenSSH client (`ssh`, `scp`, `ssh-keyscan`, `ssh-keygen`) — built into Windows 10/11 and standard Linux distros
  - `rsync` (optional on Windows; Anyspace falls back to built-in `tar` over `ssh`)
- **Remote Linux Host**:
  - SSH server (`sshd`)
  - Docker + Docker Compose (optional, only required for `compose` workspaces)

### 1. Run in Development Mode

```bash
# Terminal 1: Start the local control agent (listens on 127.0.0.1:9477)
cargo run -p anyspace-agent

# Terminal 2: Start the desktop UI
cd apps/desktop
npm install
npm run dev
```

Or launch the full Tauri desktop window directly:

```bash
cd apps/desktop
npm run tauri dev
```

### 2. Install `anyspace-runner` on Your Linux Host

Build the release runner on Linux and install it on your target host:

```bash
cargo build --release -p anyspace-runner
./scripts/install-runner.sh target/release/anyspace-runner
```

### 3. Build & Package for Release

**Linux:**
```bash
./scripts/build-release.sh
./scripts/package-linux-desktop.sh
cd apps/desktop && npm run tauri build
```

**Windows (PowerShell):**
```powershell
.\scripts\package-windows-desktop.ps1
```

### 4. Run Tests

```bash
# Rust workspace unit & integration tests
cargo test --workspace

# Desktop TypeScript & Vite production check
cd apps/desktop && npm run build
```

---

## Agent HTTP API Overview (`127.0.0.1:9477`)

| Endpoint | Method | Purpose |
| --- | --- | --- |
| `/health` | `GET` | Agent health and version |
| `/system/info` | `GET` | Client OS, architecture, home directory, default SSH key path |
| `/events` | `GET` | Server-Sent Events stream (`SSH`, `SyncProgress`, `WorkspaceObserved`) |
| `/projects/detect` | `POST` | Auto-detect project type, runtime, ports, and excludes from a local path |
| `/workspaces` | `GET`, `POST` | List workspaces or create/validate a new workspace YAML |
| `/workspaces/{name}` | `GET`, `DELETE` | Fetch redacted workspace config or delete a workspace |
| `/workspaces/{name}/diagnose` | `GET` | Run preflight checks (YAML, SSH key, host key, runner, Docker Compose) |
| `/dispatch` | `POST` | Execute workspace operations (`ssh.connect`, `sync.push`, `workspace.start`, etc.) |
| `/diagnostics/bundle` | `POST` | Export redacted diagnostics bundle |
| `/resources`, `/projects`, `/secrets` | `GET`/`POST` | Manage catalog resources, bindings, and vault secrets |
| `/mcp/tools`, `/mcp/invoke` | `GET`/`POST` | Inspect and invoke MCP-exposed operations |

---

## Documentation Map

| Document | Topic |
| --- | --- |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Component boundaries and data paths |
| [docs/SRS.md](docs/SRS.md) | Software requirements specification |
| [docs/WORKSPACE-SPEC.md](docs/WORKSPACE-SPEC.md) | Workspace YAML schema and state machines |
| [docs/SECURITY.md](docs/SECURITY.md) | Host-key trust, secret handling, and allowlisting |
| [docs/THREAT-MODEL.md](docs/THREAT-MODEL.md) | Assets, actors, and abuse cases |
| [docs/SYNC-RECOVERY.md](docs/SYNC-RECOVERY.md) | Interrupted sync recovery procedures |
| [docs/INSTALL.md](docs/INSTALL.md) | Clean-VM installation guide |
| [docs/RELEASE-RUNBOOK.md](docs/RELEASE-RUNBOOK.md) | Packaging, signing, and rollback |
