# Security

Scope: the 11 November 2026 beta. This document is the requirement. [THREAT-MODEL.md](THREAT-MODEL.md) is the abuse analysis.

## SSH

Use the operating system OpenSSH client. Pass a fixed argument vector from the agent. Verify host keys. Store accepted keys in the agent’s known-hosts file. A changed fingerprint returns `host_key_changed` and does not continue. Do not set `StrictHostKeyChecking=accept-new` for hosts the user has not approved in the UI.

Jump hosts are an extra SSH hop the user configured. Anyspace does not open its own bastion.

## Credentials

SSH private keys stay in the user’s files with the permissions OpenSSH requires. The workspace file stores `identityFile` as a path. Control-plane tokens, if any, use the OS credential store. Crash dumps and the diagnostic bundle run through a redaction step that strips PEM blocks, `Authorization` headers, and values of keys named like passwords, tokens, and connection strings.

## Network exposure

Forwarded ports bind to `127.0.0.1`. The runner does not listen. The local agent listens on `127.0.0.1` only. There is no public gateway mode in this release.

## Agent and runner privileges

The local agent runs as the logged-in desktop user. The runner runs as the SSH user and uses that user’s Docker group access. It does not sudo. Operations that would need root are refused.

Tauri capabilities allow only the commands that call the local agent. The Rust side checks the operation again. A UI bypass is not authorization.

## Allowlist

The operation list in [WORKSPACE-SPEC.md](WORKSPACE-SPEC.md) is closed. The runner resolves the workspace directory and rejects any path that leaves it after canonicalization. Compose project names are derived from the workspace name, not from a user string passed to a shell.

## Updates

Desktop artifacts are signed. Signing keys stay off the laptop image used for day-to-day coding. The [RELEASE-RUNBOOK.md](RELEASE-RUNBOOK.md) rollback path is tested before the first public download.

## Control plane

If it ships: TLS, server-side checks on every account route, rate limits on enroll and login, audit rows for enroll and revoke, and no source trees stored there. Device revocation drops that device’s API credentials. It does not delete the user’s SSH keys.

## Privacy

Collect the minimum: account email if accounts exist, device id, agent version, and error codes. Sync contents, file names in a tree, and env values are not uploaded to Anyspace servers. Retention and deletion steps are written in the privacy note before accounts are offered. Publishing the note is not a claim of a certification.

## Dependencies

Before the first packaged build, record licenses of Rust crates, npm packages, rsync, and any bundled binary. A copyleft surprise blocks the package until it is replaced or the license is accepted in writing.

## Logging

Application logs may contain workspace names, relative paths, operation codes, durations, and byte counts. They may not contain file bodies, env values, or key material.
