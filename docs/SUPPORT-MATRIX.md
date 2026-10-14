# Support matrix

Beta claims support only for the rows marked yes. Everything else gets a refusal that names this document.

## Clients

| OS | Role | Beta |
| --- | --- | --- |
| Ubuntu 24.04 and 22.04 desktop | Client and local agent | Yes, primary |
| Other glibc Linux desktops | Client | Best effort only if the Tauri build runs; not a support promise |
| macOS 14 and 15 | Client | Yes if the week-3 smoke test passes on the packaged build |
| Windows 11 | Client | Yes if the week-3 smoke test passes on the packaged build |

The client needs OpenSSH on `PATH` (`ssh`, and `sftp`) and `rsync`.

## Workspace hosts

| OS | Role | Beta |
| --- | --- | --- |
| Ubuntu 24.04 and 22.04 | Workspace host | Yes |
| Other Linux with Docker Engine and Compose v2 | Workspace host | No, until added here after a test |
| macOS or Windows as the host | Workspace host | No |

Host packages: OpenSSH server, Docker Engine, Docker Compose v2, and the Anyspace runner binary. The SSH user can run `docker` without a password prompt.

## Networks

| Path | Beta |
| --- | --- |
| SSH to a public address or a LAN address, key auth | Yes |
| SSH through a jump host in the profile | Yes |
| SSH to a host that is only reachable because the user already connected a VPN | Yes |
| Anyspace-managed NAT traversal or relay | No |
| Password SSH | No |
| SSH agent forwarding into the workspace | No |

## Runtimes

| Runtime | Beta |
| --- | --- |
| Docker Compose v2 project that matches the template contract | Yes |
| InvoxBill services template | Yes, as template one |
| A single custom container with twelve processes and no Compose services | No. That shape needs the later supervisor |
| Kubernetes | No |

## Features the UI must hide

GitHub clone, two-way sync, whole-server file browsing, public tunnels, and team roles are absent from the beta UI, not present and disabled with a shrug. A workspace file with `source.kind` other than `local`, or `sync.mode` other than `live-push`, fails validation with the schema error.

## Diagnostics the user can send

A bundle with agent version, OS, connection state, last operation codes, and a redacted sync summary. It does not include the workspace tree.
