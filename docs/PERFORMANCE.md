# Performance and availability

Targets below are gates for the beta, not a customer SLA, except the control-plane figure which applies only to that API and only if it ships.

## Reference path

Record this with every benchmark:

- Laptop OS and Anyspace build
- Host OS, Docker version, Compose version
- RTT between laptop and host (milliseconds)
- Whether the path is LAN, public SSH, or SSH over a VPN
- File mix: count, total bytes, and largest file
- Sample count

The reference path for the “under 3 seconds” and “under 2 seconds” checks is a wired or stable Wi-Fi laptop to a reachable Ubuntu host, SSH key already in the agent, host key already trusted, RTT under 50 ms. Higher RTT is reported separately. Software does not cancel distance.

## Targets

| Operation | Target | How to measure |
| --- | --- | --- |
| Connected status freshness | ≤ 2 s stale | Timestamp on the sample versus the clock on the laptop |
| Resource refresh | 1–2 s, default 2 s | Interval in the workspace file |
| SSH setup | p50 < 3 s, report p95 | From `connection.connect` to `connected` on the reference path |
| Direct-path setup including first tunnel | p50 < 3 s after SSH is up | Time to a successful request through the forward |
| Reconnect after a clean drop | ≤ 5 s after the route returns | Scripted link down/up |
| Idle agent | Report RSS and CPU | 10 minutes connected, no sync |
| File sync | Time to detect, time to first byte, completion, resume after cut | One run of many small files, one run of a few large files |
| Control-plane API | 99.9% monthly, if deployed | Health checks on the account service only |

A 99.9% month allows about 43 minutes of downtime in 30 days. That budget is for the account API. It is not a promise about the user’s ISP, VPN, or host.

## Real-time behavior in the product

- Events push connection, sync, and workspace changes. A 5 second reconcile fixes a missed event.
- Telemetry is a sample stream with timestamps. The UI drops a late sample’s numbers and shows unavailable.
- Sync progress names the path currently moving.
- Terminal input is not a beta feature. Tunnel latency is the interactive measure: a request through a forward during a sync.

## Availability design

Local-first: workspace files, known host keys, and an established SSH session do not call the control plane.

Reconnect: exponential backoff with jitter, capped, with states `offline` and `failed` kept distinct. Heartbeats detect a dead session. Duplicate start and stop calls are safe.

Durable actions: each mutating operation has an idempotency key. Timeout moves observed state to `unknown` until status returns.

Backups: if Postgres is deployed, automated backups and one restore drill happen before any external account is created.

Region: one managed region. A second region waits on a measured need. Inside that region the account API runs more than one replica.

## Account capacity

These numbers are a sizing gate for the control plane, if it ships. They are not a claim about a user’s SSH path.

| Load | Requirement |
| --- | --- |
| Accounts | 1,000,000 rows for users and their devices, with indexes that keep enroll, login, and revoke on the primary |
| Active | 100,000 concurrent account sessions (HTTPS and one SSE connection each) |
| Headroom | At least one extra replica above the count needed for 100,000 sessions, so a restart drains onto the others |
| Data path | Unchanged at this population. Sync, tunnels, and telemetry stay on the user’s SSH session |

A replica is admitted only after a soak that holds its share of idle SSE connections and still serves login and revoke. The population is not widened to 100,000 active sessions until that soak has passed on the replica count in production.

## What to publish

The beta page states the reference-path numbers that were actually measured, the host OS that was tested, and that SSH must already be reachable. It does not say “real-time” without those numbers.
