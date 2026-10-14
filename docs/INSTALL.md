# Install Anyspace (beta)

## Linux client (primary)

1. Install OpenSSH client (`ssh`, `scp`, `sftp`) and `rsync`.
2. Install the signed Anyspace desktop package from the release artifacts (or build from source).
3. On first launch the app starts the local agent on `127.0.0.1:9477` if it is not already running.
4. Open **Resources & platform** to complete first-run setup: an owner user is created automatically; add folders, S3/R2 buckets, SSH hosts, Git repos, cron jobs, SMTP/LLM credentials, and optional team users. Secrets are stored under `~/.anyspace/secrets` (mode `0600`), not in exported catalog JSON.
5. Optional CLI tools: `gh`, `rclone`, `aws`, `docker`, `git` — detected on the **Utilities** section of the platform panel.

## Workspace host (Ubuntu 22.04 / 24.04)

1. Install Docker Engine and Compose v2, OpenSSH server.
2. Build or copy `anyspace-runner` to the host `PATH`.
3. Run `scripts/install-runner.sh` from the release tree.
4. Ensure the SSH user can run `docker` without a password prompt.

## First workspace

1. Copy [examples/invoxbill.workspace.yaml](../examples/invoxbill.workspace.yaml) to `~/.anyspace/workspaces/<name>.yaml`.
2. Edit `connection`, `source.path`, and `ports`.
3. From the desktop **Diagnostics** panel or CLI: `anyspace-agent diagnose <name>` — all checks green.
4. Connect in the **Connection** panel; trust the host key when prompted.
5. Run `./scripts/smoke-real-host.sh <name>` before widening beta access.

See [REAL-HOST-GATE.md](REAL-HOST-GATE.md) and [RELEASE-CANDIDATE.md](RELEASE-CANDIDATE.md).
