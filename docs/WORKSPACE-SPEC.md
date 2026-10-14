# Workspace and operation contracts

Status: locked. Schema version `1`.

## Workspace file

Path on the laptop: `~/.anyspace/workspaces/<name>.yaml`.

```yaml
version: 1
name: invoxbill
source:
  kind: local
  path: /mnt/primary/invoxbill-dev
connection:
  kind: ssh
  host: 203.0.113.10
  user: dev
  port: 22
  identityFile: ~/.ssh/id_ed25519
  jumpHost: null
sync:
  mode: live-push
  delete: false
  exclude:
    - .env
    - .git
    - node_modules
    - dist
runtime:
  template: invoxbill-services
  memory: 9g
  cpus: 3
ports:
  - local: 3000
    remote: 13000
  - local: 3006
    remote: 13006
data:
  database: dev
  kafkaGroup: invoxbill-dev
```

`connection.host` may be an SSH config alias only when the agent resolves it through the user’s `ssh` and still shows the resolved host key prompt. Prefer a literal host in exported files so an export does not depend on a private SSH config.

### Field rules

| Field | Rule |
| --- | --- |
| `version` | Integer. Unknown versions are refused with a migration hint. |
| `name` | Lowercase letter, then lowercase letters, digits, or hyphen. 1–40 chars. |
| `source.kind` | `local` only in schema 1. |
| `source.path` | Absolute path on the laptop. Must exist before sync. |
| `connection.kind` | `ssh` only in schema 1. |
| `sync.mode` | `live-push` only in schema 1. |
| `sync.delete` | Boolean, default false. |
| `sync.exclude` | List of path patterns relative to the source root. Defaults always include `.env` and `.git` and cannot be removed. |
| `runtime.memory` | Docker-style size, applied on create and recreate. |
| `runtime.cpus` | Number greater than 0, applied on create and recreate. |
| `ports[].local` and `remote` | 1–65535. Local bind is `127.0.0.1`. |
| `data` | Template-specific map. Values are strings. The InvoxBill template requires `database` and `kafkaGroup`. |

Secrets are not fields. A template may name env files that stay on the host and are edited through the masked file view.

## Template contract

A template is a directory shipped with the app or imported by the user:

```
templates/<id>/
  compose.yaml
  template.yaml
```

`template.yaml` lists services, the host port each one must answer on, required `data` keys, and optional denylist entries. A denylist entry is a key plus a SHA-256 of the forbidden value. The agent hashes the configured value and refuses start on match. The forbidden plaintext is not stored in the template the user can open by accident; the hash is.

The InvoxBill template’s denylist covers the production database URL and the production Kafka group. Start fails closed when `data.database` or `data.kafkaGroup` hashes to those values.

Compose is the beta supervisor. Each service in `template.yaml` maps to a Compose service name. Start, stop, restart, and logs take that name. Health is a TCP check, from the host, against the declared port.

## Remote layout

```
~/anyspace/<name>/          workspace directory, sync destination
~/anyspace/<name>/compose/  rendered compose project
```

The runner refuses paths that escape `~/anyspace/<name>` after symlink resolution.

## Operations

Every operation has a name, typed input, a timeout, and a result. The agent and the runner share this list. Unknown names are rejected.

| Operation | Input | Result |
| --- | --- | --- |
| `connection.test` | profile id | ok, or a typed connection error |
| `connection.connect` | profile id | state `connected` plus host-key fingerprint |
| `connection.disconnect` | profile id | tunnels closed, session gone |
| `tunnel.open` | workspace, local port, remote port | listener pid and bind address |
| `tunnel.close` | tunnel id | listener gone |
| `telemetry.sample` | profile id | cpu, memory, disk, network, timestamp, or `unavailable` |
| `workspace.status` | name | desired state, observed state, services |
| `workspace.start` | name, idempotency key | observed state |
| `workspace.stop` | name, idempotency key | observed state |
| `workspace.restart` | name, service or whole project | observed state |
| `workspace.remove` | name, confirm token | runtime removed |
| `workspace.logs` | name, service, tail | chunked log text |
| `sync.preview` | name | path list, including deletions if delete is on |
| `sync.push` | name | progress events, then summary |
| `sync.cancel` | name | transfer stopped, last good file recorded |
| `file.list` | name, relative path | entries under the workspace root |
| `file.get` | name, relative path | bytes or a streamed temp file |
| `file.put` | name, relative path | size written |

There is no operation that takes a shell command.

### Result envelope

```json
{
  "ok": true,
  "operation": "workspace.start",
  "idempotencyKey": "8c1a",
  "observed": "running"
}
```

Errors use `ok: false` and a stable `code`: `host_key_changed`, `auth_failed`, `timeout`, `denied`, `outside_root`, `template_policy`, `unavailable`, `conflict_remote_newer`.

## Events

The agent pushes these to the desktop on a local stream:

- `connection.state`
- `telemetry.sample`
- `sync.progress` with the current path
- `workspace.observed`
- `tunnel.changed`

The desktop also reconciles with `workspace.status` and `connection` state on a 5 second timer so a missed event does not stick.

## Credential references

`identityFile` is a path. Control-plane session tokens, when they exist, live in the OS credential store under `anyspace/device`. Logs print the path, never the key material.
