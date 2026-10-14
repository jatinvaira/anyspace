# Complexity and sync safety

Engineering gates for algorithmic cost and sync correctness. Unit tests assert properties and bounds, not wall-clock timings.

## Hot paths

| Component | Time | Space | Notes |
| --- | --- | --- | --- |
| Telemetry ring push/latest | O(1) | O(capacity) | Fixed capacity, overwrite oldest |
| Exclude match | O(patterns) per path | O(patterns) | Compiled glob set |
| Sync plan | O(n) | O(n) | n = files in local snapshot |
| File list (one level) | O(entries) | O(entries) | No full-tree walk on open |
| Host-key map lookup | O(1) expected | O(hosts) | |
| Event reconcile | O(1) per event | O(workspaces) | Last observed wins |
| MCP tool dispatch | O(1) expected | O(1) | Same allowlist as runner |
| Idempotency store | O(1) expected | O(keys) | |

## Sync safety contract

- Scan is a snapshot. Files that change after listing are handled on the next run.
- Same size and same mtime ⇒ skip upload unless the user opts into checksum on candidates.
- `.env` and `.git` are always excluded.
- Delete is off by default. When on, a dry-run lists deletions before apply.
- Interrupted transfers are not marked complete. Resume uses verified remote size.
- Remote newer ⇒ `conflict_remote_newer`, no overwrite in one-way beta.
- Paths must stay under the workspace root after canonicalization.

## Optimistic UI

- Desired intent updates immediately in the UI.
- Observed state comes from agent events or reconcile.
- Timeout ⇒ observed `unknown`, never success.
