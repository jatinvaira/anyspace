# Sync recovery

## Interrupted push

- `rsync` runs with `--partial`. A cut mid-file leaves a partial remote file; the next push does not mark the transfer complete until rsync succeeds.
- `sync.cancel` stops the local rsync child and returns `last_completed_path` when recorded.

## Unreachable host

- Runner or SSH errors return `unavailable`. Observed workspace state becomes `unknown` on timeout.
- Run `cargo run -p anyspace-agent -- diagnose <workspace>` after the path returns.

## Delete

- `sync.delete` in the workspace file defaults to `false`.
- Remote delete requires `delete_confirmed: true` on `sync.push` and a dry-run preview that lists deletions.

## Excludes

- `.env` and `.git` are always excluded and cannot be removed from the set.
