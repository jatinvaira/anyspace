# Release runbook

For the 11 November 2026 beta. One developer. One managed region if the control plane ships.

## Before a download exists

1. Acceptance rows in [ACCEPTANCE.md](ACCEPTANCE.md) have a recorded run, or the limited-beta note lists the failures.
2. [SUPPORT-MATRIX.md](SUPPORT-MATRIX.md) matches the builds that will be linked.
3. Privacy note matches the real data flow. If accounts were cut, the note says the app does not send the tree or the workspace file to an Anyspace server.
4. Licenses of bundled tools are recorded.
5. Install doc covers: install the package, install OpenSSH and rsync, add a host, accept the host key, create a workspace from a template, open a forwarded port.

## Build

1. Tag `v0.1.0-beta.N`.
2. Produce signed Tauri bundles for each client OS marked yes.
3. Produce the Linux runner binary and a checksum.
4. If the control plane is in this beta: build the Go binary, run migrations, confirm health.

Signing keys are not stored in the git repo.

## Deploy the control plane

Skip this section when the week-2 gate cut accounts.

1. Take a database backup.
2. Deploy the single binary.
3. Run migrations forward.
4. Check account health.
5. Confirm an existing enrolled device can still call enroll-status.
6. If the new binary fails health, redeploy the previous binary. Migrations in the beta must be backward compatible with the previous binary, or the rollback step includes a tested down migration.

## Desktop update

1. Publish the signed bundle to the update feed.
2. Install over a previous beta on one machine per supported OS.
3. Confirm the agent restarts and an existing workspace connects.

## Rollback

Desktop: the previous signed installer remains available at a stable URL named in the release notes. The user reinstalls that build. Workspace files in `~/.anyspace` stay. The runner on the host is rolled back by reinstalling the previous runner binary if the new one rejects schema 1.

Control plane: redeploy the previous image and restore the backup taken in the deploy step if the new migration cannot be reversed.

A rollback drill on a throwaway account is part of week 3, before the external tester.

## Cohort

1. Invite a handful of people who already have Ubuntu and SSH.
2. Watch install failures, host-key errors, sync errors, and crash diagnostics.
3. Widen only after the security and data-integrity rows are still green on the build they installed.

## Incident

Connection failures on the user’s host are support, not an Anyspace outage. An outage is the account API down, a bad update that breaks launch, or a defect that can delete or leak files. For a data-loss defect, stop widening, pull the update feed, and publish the rollback link.
