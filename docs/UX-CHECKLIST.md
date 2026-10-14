# UX and beta feature checklist

Tracks remaining work against [SRS.md](SRS.md), [ACCEPTANCE.md](ACCEPTANCE.md), and desktop panels in [apps/desktop/src/panels/registry.ts](../apps/desktop/src/panels/registry.ts).

## De-demo (production paths)

- [x] Runner `sync.preview` denied (agent-only)
- [x] No `/tmp/anyspace` fallback in runner
- [x] Tunnels load ports from `GET /workspaces/:name`
- [x] Files download uses inline notice (no `alert`)
- [x] Service health uses TCP port checks on host
- [x] Removed deprecated `real_host_gate` test crate

## Release gate (Phase 0)

- [ ] `./scripts/smoke-real-host.sh <workspace> --destructive` pass on dedicated test host
- [ ] Manual: host key changed blocks connect
- [ ] Manual: rsync interrupt → resume ([SYNC-RECOVERY.md](SYNC-RECOVERY.md))
- [ ] Release binary smoke (`ANYSPACE_AGENT_BIN=...`)

## Agent (Phase 1)

- [x] SSE `/events` stream
- [x] Reconnect loop + tunnel restore + jitter + session probe
- [x] Sync progress events
- [x] SFTP `file.get` / `file.put` on agent
- [x] `workspace.restart` on runner
- [x] InvoxBill template denylist
- [x] Telemetry CPU/mem/disk/net on runner
- [x] `GET /workspaces`, diagnose, diagnostics bundle

## Desktop shell (Phase 2–3)

- [x] Agent health gate + Tauri sidecar path (`package-linux-desktop.sh`)
- [x] Shared `AgentEventsProvider` (single SSE)
- [x] Workspace picker
- [x] Onboarding when no workspaces
- [x] Status bar + SSE connection state
- [x] Tunnels + Diagnostics panels
- [x] Panel UX: sync progress, runtime restart, logs service field, telemetry metrics

## Packaging (Phase 4)

- [x] Linux RC packaging script [package-linux-desktop.sh](../scripts/package-linux-desktop.sh) + Tauri `externalBin` sidecar
- [ ] Signed Linux package per [RELEASE-RUNBOOK.md](RELEASE-RUNBOOK.md) (signing keys off-repo)
- [x] [INSTALL.md](INSTALL.md) clean-VM path
- [ ] Acceptance table recorded in [ACCEPTANCE.md](ACCEPTANCE.md) — use [ACCEPTANCE-RUN.md](ACCEPTANCE-RUN.md)
