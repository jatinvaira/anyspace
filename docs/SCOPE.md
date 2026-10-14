# Scope

Status: reopened 14 October 2026 for the **full resource platform** goal: catalog of storages, hosts, repos, cloud credentials, schedules, users/ACL, email/LLM keys, and multi-device export—implemented in phased releases while the SSH workspace beta path must keep passing smoke. Defects and platform work proceed in parallel; unrelated features still need a written reason tied to acceptance or platform phases.

## Beta, in

The paid-ready story is the free personal edition first. Billing UI waits until the core path is solid. The beta still has a place to put a plan later.

1. Desktop UI on Tauri for Linux, with macOS and Windows builds if the same shell passes smoke tests.
2. Local Rust agent: SSH profiles, host keys, reconnect, tunnels.
3. Live host telemetry: CPU, memory, disk, network, with stale detection.
4. Workspace create, start, stop, restart, remove, status, and logs.
5. Docker Compose on Linux, limits from the workspace file.
6. One-way incremental sync, resume, visible excludes, dry-run before delete.
7. File list, download, and upload inside the workspace directory.
8. Loopback port forwards only.
9. Template contract, with InvoxBill services as template one, including the production database and Kafka-group refusal.
10. Export and import of workspace files.
11. Signed desktop packages, a support matrix, and a diagnostic bundle.
12. Accounts, device enroll, and revocation only if the week-2 gate passes.

## Next release

Ship after the beta has been used on a real tree.

- GitHub as a source: repo slug and branch, auth stays in `gh`, first action is clone.
- Two-way sync and conflict handling.
- Tailscale or other overlay names as SSH endpoints the user already has.
- Managed NAT traversal and a relay.
- Shared hosts, roles, and an audit log of recreate.
- Per-process supervisor inside a single container, for templates that are not Compose-native.
- Storage mounts.
- Scheduled jobs.

## Out

- Hosted VMs and a cloud IDE.
- Anyspace-operated WireGuard or a private relay fleet.
- GPU pools and distributed scheduling.
- Remote desktop streaming.
- SSO, SCIM, and enterprise compliance packs.
- A file browser for the whole server.
- A free-form shell in the GUI.
- Kubernetes, Kafka, and Redis as part of Anyspace itself.
- A custom sync protocol.

## Pricing stance

The free edition is personal: local workspaces, SSH, sync, tunnels. A paid plan, when it exists, adds team controls and configuration backup. The beta does not need a full entitlement system. If accounts slip, the beta is free and local.

## Explicit non-goals from the current InvoxBill console

The GTK window and `scripts/remote-dev.sh` stay the internal console until Anyspace replaces that workflow. Anyspace does not grow more buttons on that script. The workspace file and the local agent are the source of truth.
