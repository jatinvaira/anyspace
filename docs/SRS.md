# Software requirements specification

| | |
| --- | --- |
| Product | Anyspace |
| Version | 1.0-beta |
| Status | Locked for the 11 November 2026 beta |
| Audience | The developer building the beta, and the first external testers |

## 1. Purpose

Anyspace lets a developer edit on a small laptop and run the project on a Linux machine they already operate. Ports on that machine appear on localhost. File changes move to the remote tree without a full recopied repository on every save. The laptop UI stays usable while transfers and telemetry run.

InvoxBill is template number one: a heavy Nx/Nest tree, many services, ports that must look local. The product is the workspace controller, not that one stack.

## 2. Product boundary

Three offers stay separate.

| Offer | Beta stance |
| --- | --- |
| Internal console for one monorepo | Replaced by the general workspace model. The InvoxBill tree is a template. |
| Workspace software on a server the customer already runs | This is the product. Priced later per seat. |
| Hosted cloud IDE | Out of scope. Anyspace does not rent VMs, images, or idle time. |

The customer supplies Ubuntu, Docker, and SSH, or an existing VPN that presents an SSH endpoint. Anyspace supplies the desktop, the local agent, the workspace record, and the Linux runner.

## 3. Users

| Actor | Need |
| --- | --- |
| Solo developer | Connect a personal Linux host, run one workspace, forward ports, sync code. |
| Studio engineer | Same flow on a shared build machine the team already pays for. Team roles wait. |
| Operator (later) | Accounts, device revocation, backups. Present only if week 2 holds. |

No free-form shell is part of the product. Operations are named and allowlisted.

## 4. Definitions

| Term | Meaning |
| --- | --- |
| Workspace | A named record: source, connection, sync, runtime, ports, and data policy. |
| Local agent | Rust process on the developer machine. Owns sessions, tunnels, sync, and telemetry collection. |
| Connection | How the laptop reaches the host. For this beta, an SSH target. |
| Source | Where the tree comes from. For this beta, a local checkout. |
| Runtime | What runs on the host. For this beta, a Docker Compose project. |
| Tunnel | An SSH local forward. Bind address defaults to loopback. |
| Control plane | Optional Go service for accounts and device records. Core SSH work does not depend on it. |

## 5. Assumptions

- The user can already SSH to the host with a key, or reach that SSH endpoint through a VPN they operate.
- The host is Linux and can run Docker Compose.
- The desktop has OpenSSH client available.
- Git history stays on the laptop. The remote tree is a working copy. `.git` is excluded from sync.
- A direct data path over SSH is enough. A relay is a later product.

## 6. Functional requirements

### 6.1 Connection

| ID | Requirement |
| --- | --- |
| FR-CON-01 | The user saves an SSH profile: name, user, host, port, identity file, and optional jump host. |
| FR-CON-02 | A connection test reports success, authentication failure, timeout, or host-key mismatch as distinct results. |
| FR-CON-03 | Host keys are verified. An unknown key requires an explicit trust decision. A changed key stops the connection until the user accepts the new key. |
| FR-CON-04 | Connection state is one of `connecting`, `connected`, `offline`, `failed`. These are not interchangeable. |
| FR-CON-05 | After a transient drop, the agent reconnects with bounded exponential backoff and jitter, and restores tunnels that the workspace still wants. |
| FR-CON-06 | Disconnect closes sessions and forwards owned by that connection and leaves no orphaned local listeners. |

### 6.2 Tunnels

| ID | Requirement |
| --- | --- |
| FR-TUN-01 | A workspace declares local and remote ports. Forwards bind to `127.0.0.1` unless the user explicitly chooses another loopback-only address. |
| FR-TUN-02 | Each tunnel records bind address, ports, owning process, and cleanup result. |
| FR-TUN-03 | Opening a management port on a public interface is refused. |

### 6.3 Telemetry

| ID | Requirement |
| --- | --- |
| FR-TEL-01 | While connected, the UI shows host CPU, memory, disk, and network with units and a sample timestamp. |
| FR-TEL-02 | A failed or late sample is shown as unavailable. It is never shown as zero. |
| FR-TEL-03 | Collection runs off the UI thread. A slow sample does not freeze the window. |
| FR-TEL-04 | Refresh interval defaults to 2 seconds and is configurable per workspace between 1 and 10 seconds. |

### 6.4 Workspace lifecycle

| ID | Requirement |
| --- | --- |
| FR-WS-01 | A workspace is a versioned file. The schema is validated before any remote action. |
| FR-WS-02 | Desired state and observed state are stored separately. Start, stop, and restart are retry-safe. |
| FR-WS-03 | The user can create, start, stop, restart, and remove the runtime for one workspace. |
| FR-WS-04 | The Linux runtime is a Docker Compose project in that workspace directory, with memory and CPU limits taken from the workspace record and applied when the runtime is created or recreated. |
| FR-WS-05 | The user can read runtime status and service logs. Logs are tail-able and do not require a shell. |
| FR-WS-06 | Remove deletes that workspace’s runtime and recorded tunnels. It does not delete unrelated directories on the host. |
| FR-WS-07 | A template can declare a boot command. The InvoxBill services template is the first template. Other compose files are accepted if they match the template contract in [WORKSPACE-SPEC.md](WORKSPACE-SPEC.md). |

### 6.5 Files and sync

| ID | Requirement |
| --- | --- |
| FR-SYNC-01 | Sync mode for the beta is one-way live push from the local source to the workspace directory on the host. |
| FR-SYNC-02 | Transfers are incremental. A change sends the changed paths, not a fresh copy of the whole tree, after the initial sync. |
| FR-SYNC-03 | An interrupted transfer resumes or restarts from a verified boundary without truncating a completed remote file into a partial one. |
| FR-SYNC-04 | Deletion on the remote is off unless `sync.delete` is true. A destructive sync requires a dry-run preview that lists planned deletions. |
| FR-SYNC-05 | Default excludes include `.env`, `.git`, `node_modules`, and `dist`. The workspace may add excludes. Excludes are visible in the UI. |
| FR-SYNC-06 | Secret-shaped files that match the exclude list are not transferred. Values read from env files in the file browser are masked. |
| FR-SYNC-07 | If the remote file is newer than the local file, that path pauses and the UI names it. The beta does not merge. |
| FR-SYNC-08 | The sync log names each path sent or skipped. |
| FR-FILE-01 | List, download, and upload are limited to the workspace directory on that connection. |
| FR-FILE-02 | Progress, cancellation, byte counts, and failure reason are visible. A large transfer does not block tunnel traffic or status events. |

### 6.6 Safety checks before start

| ID | Requirement |
| --- | --- |
| FR-SAFE-01 | Start is refused when a template denylist matches the workspace data policy. The InvoxBill template refuses a database URL or Kafka consumer group that equals the production values shipped with that template. |
| FR-SAFE-02 | The refusal names the field. It does not print the secret value. |
| FR-SAFE-03 | Health for a template reports each declared service port, not a single gateway check. |

### 6.7 Configuration

| ID | Requirement |
| --- | --- |
| FR-CFG-01 | Workspace files export and import with schema version and validation errors that name the field. |
| FR-CFG-02 | Private keys and tokens are not written into the workspace file or export bundle. The file stores a path or a reference to the OS credential store. |

### 6.8 Optional accounts

These requirements apply only if the week-2 gate passes. Otherwise they leave the beta.

| ID | Requirement |
| --- | --- |
| FR-ACC-01 | A user can create an account and enroll the local agent as a device. |
| FR-ACC-02 | Revoking a device invalidates that device’s control-plane credentials. Existing SSH keys on the user’s machines are untouched. |
| FR-ACC-03 | Enrollment, revocation, and account changes are audit records. |

## 7. Non-functional requirements

### 7.1 Performance

Targets are engineering gates, measured on a known host with keys already loaded. Numbers are in [PERFORMANCE.md](PERFORMANCE.md).

| ID | Requirement |
| --- | --- |
| NFR-PERF-01 | Dashboard samples are at most 2 seconds stale under the reference network in the performance doc. |
| NFR-PERF-02 | SSH session setup to a reachable host with a trusted key finishes in under 3 seconds at p50 on the reference path. |
| NFR-PERF-03 | Bulk transfer and interactive tunnel traffic use separate SSH channels or sessions so a sync cannot stall a forwarded port’s responsiveness. |
| NFR-PERF-04 | UI interactions stay under a frame of work on the UI thread. Scans, hashing, and transfer run in the agent. |

### 7.2 Availability

| ID | Requirement |
| --- | --- |
| NFR-AVL-01 | An established SSH session, its tunnels, and a local workspace file keep working when the optional control plane is down. |
| NFR-AVL-02 | Reconnect targets recovery within 5 seconds after the path returns, on the reference network. |
| NFR-AVL-03 | Commands are idempotent. A timeout does not mean the remote side failed to run. The agent reconciles observed state. |
| NFR-AVL-04 | If a control plane ships, its monthly availability objective is 99.9% for account and device APIs only. That figure does not cover the user’s network or host. |
| NFR-AVL-05 | If a control plane ships, it holds 1,000,000 accounts and 100,000 concurrent account sessions on stateless replicas. Losing one replica reconnects those clients to a remaining replica and does not stop SSH, tunnels, sync, or local telemetry. |

### 7.3 Security

Detailed controls are in [SECURITY.md](SECURITY.md).

| ID | Requirement |
| --- | --- |
| NFR-SEC-01 | Remote actions are an allowlist. There is no `execute(command)` operation. |
| NFR-SEC-02 | Secrets do not appear in logs, crash reports, or exported config. |
| NFR-SEC-03 | The agent runs as the desktop user. Remote Docker uses the SSH user’s Docker access. |
| NFR-SEC-04 | Packaged desktop builds are signed. A failed update has a documented rollback. |

### 7.4 Operability

| ID | Requirement |
| --- | --- |
| NFR-OPS-01 | Install and first connection are possible from the published instructions without a developer present. |
| NFR-OPS-02 | Diagnostics export a bundle: agent version, connection state, last errors, OS, and sync summary, with secrets redacted. |
| NFR-OPS-03 | Unsupported OS, Docker, or SSH versions are refused with the support-matrix reason. |

## 8. External interfaces

| Interface | Contract |
| --- | --- |
| Desktop to local agent | Loopback HTTP or the Tauri command boundary, only to the agent API in [WORKSPACE-SPEC.md](WORKSPACE-SPEC.md). |
| Local agent to host | OpenSSH: exec of allowlisted runner commands, SFTP, and local port forwards. |
| Local agent to control plane | HTTPS for account and device calls, when that service exists. |
| User-facing ports | Loopback forwards only. |

## 9. Data recorded

On the laptop: workspace files, known host keys, sync cursors, tunnel records, and redacted logs.

On the host: the workspace directory, Compose project, container limits, and service logs under that directory.

In the control plane, if present: account, device id, revocation state, and audit rows. Source trees and env files stay off that server.

## 10. Traceability

Each beta acceptance check in [ACCEPTANCE.md](ACCEPTANCE.md) cites the requirement IDs above. A requirement with no test is not part of the release claim.
