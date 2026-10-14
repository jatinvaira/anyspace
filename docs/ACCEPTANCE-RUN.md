# Acceptance run log (template)

Record one row per section in [ACCEPTANCE.md](ACCEPTANCE.md) when the check passes on a real environment.

| Field | Value |
| --- | --- |
| Date | YYYY-MM-DD |
| Tester | |
| Client OS | |
| Host OS | |
| Network | RTT, VPN yes/no |
| Git commit | |
| Agent | release `target/release/anyspace-agent` |
| Runner | release `target/release/anyspace-runner` |

## Commands

```bash
./scripts/build-release.sh
ANYSPACE_AGENT_BIN=$PWD/target/release/anyspace-agent ./scripts/smoke-real-host.sh <workspace> --destructive
```

## Manual P0

- [ ] Host key changed blocks with `host_key_changed`
- [ ] Rsync interrupt → resume per [SYNC-RECOVERY.md](SYNC-RECOVERY.md)

## Desktop RC

```bash
cd apps/desktop && npm run tauri build
```

Install the bundle on a clean VM per [INSTALL.md](INSTALL.md).
