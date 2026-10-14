# Threat model

Status: beta, 14 October 2026. Review again before widening past the first cohort.

## Assets

| Asset | Where it lives | Impact if lost or changed |
| --- | --- | --- |
| Source tree | Laptop and workspace directory on the host | Lost work, leaked private code |
| SSH private key | Laptop, outside the workspace file | Full access as that user on the host |
| Host key store | Local agent | Silent connection to an impostor if checks are skipped |
| Workspace runtime | Docker on the host | Compute abuse, data written to attached services |
| Env and data policy | Host workspace, masked in the UI | Production credentials or a shared production database |
| Account token | OS credential store, if accounts exist | Control-plane actions as that user |

## Actors

| Actor | Capability |
| --- | --- |
| Workspace owner | SSH as themselves, starts runtimes, syncs files |
| Other people on the host | Whatever that host already allows |
| Network attacker | Can attempt to intercept a new SSH connection |
| Malicious workspace file | Can try path escapes, port binds, and template abuse if imported |
| Stolen laptop | Can use unlocked keys and local workspace files |

Anyspace does not yet model a hostile teammate with a shared login. Team roles are a later release. Until then, everyone with the SSH key is the owner.

## Abuse cases and responses

| Case | Response |
| --- | --- |
| Attacker presents a new host key | Connection stops until the user accepts the fingerprint |
| Imported workspace points a sync path at `/` or another repo | Validation requires an existing directory; delete defaults off; dry-run is mandatory before delete |
| Imported file asks for a public bind | Schema and tunnel code force `127.0.0.1` |
| Caller sends `execute` or a shell metacharacter as an operation | Agent and runner reject unknown operations; arguments are not passed through a shell |
| Sync includes `.env` | Built-in exclude cannot be turned off |
| Template data matches production | Start returns `template_policy` and does not create the runtime |
| Remote file edited on the host, then a push | Path pauses on `conflict_remote_newer` |
| Control-plane token stolen | Revoke the device. SSH keys remain a separate incident on the user’s side |
| Agent asked to read a log outside the workspace | `outside_root` |
| Desktop UI compromised by a malicious page in the webview | Tauri capabilities limit commands; agent still allowlists operations |

## Out of model for this beta

- Protecting the host from the SSH user. That user already has Docker.
- Hiding the project from root on the host.
- Stopping a user who turns on `sync.delete` and confirms a dry-run that lists their files.
- NAT traversal attacks against a relay, because there is no relay.

## Residual risk

The SSH user can still damage that host with Docker. Anyspace narrows its own API so the desktop is not a second, wider shell. The honest limit is the user’s SSH account.
