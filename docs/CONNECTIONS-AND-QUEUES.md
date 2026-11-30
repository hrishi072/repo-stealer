# Encrypted connections and durable refresh queues

This alpha.9 development increment adds connection metadata and durable capture evidence. Bounded [provider discovery](DISCOVERY.md) is accepted separately; remaining readiness/platform hardening and combined release gates remain open. This increment passed [Full Linux/Windows acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/46475058049) on signed `d65c4af4d567a240ec772201f877a84274153cb1`; alpha.8 remains the published release.

## Connections

Open **Settings → Connection profiles** while a vault is unlocked. Save a label, GitHub/GitLab provider and optional self-hosted HTTPS instance root (including a URL prefix). Empty instance selects the provider's cloud endpoint. Saving validates and normalizes the URL without contacting a host. Edit creates a new encrypted revision; Remove writes an encrypted tombstone. Neither operation deletes captured repositories or historical evidence. Old backup copies retain their historical metadata.

Profiles contain no tokens, passwords, private keys, key paths, CA paths or SSH trust approval. Loading a saved connection fills provider/instance fields and clears transient credentials. Loading a different connection supersedes a displayed migration review; prepare a fresh plan before execution. A profile is a convenience, not authentication or renewed server trust.

A durable HTTPS source can bind to an exact profile ID/revision/SHA-256. Its clone origin and instance-path prefix must match. Editing/removing that profile makes the old binding stale; create a newly reviewed queue attempt. SSH/local sources remain explicit coordinates rather than inheriting provider credentials or an assumed SSH host. Alternate SSH hosts still need independent fingerprint review.

## Build, review and run a queue

In **Transfers → Refresh & bulk → Refresh archives**, add up to 100 sources with unique new snapshot names and explicit LFS policy, give the queue a label, then **Save encrypted queue**. Creation stores metadata only and starts no network/Git activity. Choose **Review queue** to open an existing queue. Review the exact source/name/policy/binding and provide fresh per-item credentials, CA/key paths and SSH host approval before **Run reviewed captures**. Queue metadata is fixed for that attempt; use requeue to change it.

The Rust worker owns the entire sequential run. Navigation or loss of the renderer cannot schedule an extra item or replay a completed snapshot. One vault writer and one active repository are retained, alongside existing bounded LFS workers. Readiness, no-overwrite publication, source-mutation checks and Git/LFS authentication remain in the existing capture implementation. This is a full newer-source capture, not byte-level transfer resume or writes into an existing destination.

Every item has a stable attempt ID. Before traffic the service validates the entire pending input set, matching reviewed source/name/LFS/profile fields and rejecting existing snapshot names, duplicate/missing attempts, stale queue revisions, stale profile references and inappropriate credentials. Secrets belong only to the run request. Local paths must be absolute on the current OS at execution; queued paths remain opaque encrypted references during recovery. Source and destination credentials remain separate.

Before each capture, a running intent is committed. Only after successful snapshot publication does a second record bind the result to the committed object's ID, name, SHA-256 and size. Failure stops scheduling by default. Failure records use fixed codes rather than arbitrary provider/Git output or credentials. A successful capture is retained even if a later item fails or a cancellation arrives. The queue is successful only if all items are captured.

## Pause, cancellation and interruption

**Pause after current** is acknowledged against the same control mutex used to claim the next item. The already claimed capture may finish, then pending work remains paused. Continuing requires a fresh run request and explicit review of the remaining pending items; captured/failed/cancelled items are never silently retried.

**Stop batch** requests cancellation of that exact job, stops new scheduling and lets workers drain/clean up. **Stop and lock** waits for that drain, rechecks the selected vault and calls the normal lock gate before reporting it locked. Stale pause/cancel job IDs are refused under the engine mutex. OS filesystem/name-resolution work has no instant-cancellation guarantee. A stopped batch can contain preserved successful captures, and is not a green batch result.

A process crash after intent but before a committed result leaves a persisted running attempt. Reopening/recovery displays **interrupted / needs review**, not success. A snapshot with the same name might exist after a crash between publication and the result write; the service never adopts it or automatically replays that attempt. Inspect the archive, then **Requeue unfinished with new names**. A requeue has a new queue ID and new attempt IDs, with references to the prior queue revision/attempt. Completed attempts are excluded. The original evidence remains intact.

On restart, backup recovery or another OS, no queue runs automatically. Paused pending work needs an explicit run review; interrupted work needs new attempts. Reselect encrypted working storage and any machine-specific source/key/CA locations. Do not translate paths or reuse restored trust automatically. SSH LFS remains outside the existing capture support.

## Encrypted records and compatibility

The existing authenticated catalog, object and `.rsbackup` formats remain unchanged. Profiles and queue revisions are ordinary encrypted vault objects, so they travel in same-key backups. There is no plaintext database, browser storage, credential store or sidecar journal. Optional record-type cache entries are presentation hints, not execution authority; recovery works without that disposable cache.

Workflow envelope schema 1 stores logical ID, revision, previous-record SHA-256 and typed data. Logical names use `connection-profile-ID-REVISION` or `refresh-queue-ID-REVISION`, with a 32-hex ID and eight-digit revision. Readers authenticate the latest object, require its identity/type to match its canonical name, and check the previous catalog entry/hash/order. A missing, damaged, unsupported or malformed latest revision is unreadable; readers do not fall back to an older pending record. No destructive format contraction is introduced. Older vault/backup readers can preserve these objects as opaque records; they do not implement the new workflow UI.

Limits: 100 active profiles, 100 items per queue, 1 MiB per workflow record and 10,000 journal records per category. Queue listings are paginated. Immutable full-state revisions trade some metadata storage for simple recovery and auditability. No compaction or erasure of historical records is performed. Completion evidence records successful publication at that time; ordinary vault verification and full restore checks remain necessary to establish current payload integrity.

## CLI

```sh
repo-stealer workflows list VAULT
repo-stealer workflows inspect VAULT QUEUE_ID
repo-stealer workflows apply VAULT --secrets-stdin
repo-stealer workflows apply VAULT --secrets-stdin --work-root ENCRYPTED_ROOT
```

`list`/`inspect` prompt for the vault passphrase or accept `--password-stdin` and explicitly print decrypted metadata. `apply` reads up to 4 MiB of JSON from stdin: `{"vault_passphrase":"...","request":{...}}`. Never put credentials in argv, environment variables or a plaintext request file. Request kinds are `save_profile`, `remove_profile`, `create_queue` and `run_queue`. Mutating requests include expected revisions/references; run requests include each attempt's exact reviewed draft plus transient credentials. `--work-root` is required only for `run_queue`. Ctrl-C cancels the active capture and stops scheduling. A stopped/failed queue exits nonzero after printing its metadata result; an interrupted result is never presented as complete.

Both desktop and CLI use `repo-stealer-workflows`, which composes existing vault/Git/provider code without new external dependencies. No bulk destination creation, existing-repository sync writes, automatic retry or provider permission expansion is added.

## Verification

Unit tests cover profile normalization/removal, stale revisions/origins, duplicate attempts/names, pause/continue, cancellation, fixed failure codes, credential-field rejection, malformed latest records and a deterministic crash after publication before the result write. All 52 local Rust tests (one privileged test excluded) and 42 browser regressions pass. The published alpha.8 CLI verified the new golden backup/restored vault. Browser tests cover profile CRUD, safe labels, credential/review invalidation, queue review/recovery/requeue and stop-and-lock. Native CLI and WebKitGTK/WebView2 fixtures exercise real encrypted storage, source captures, independent restore and cross-OS backups. `workflows-v1.rsbackup` is a synthetic schema-1 recovery vector; its passphrase/contents are documented in the fixture README. [Full Linux/Windows acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/46475058049) passed on signed `d65c4af4d567a240ec772201f877a84274153cb1`, including release-mode Rust suites, 42 browser tests per OS, both native desktops, verified LUKS/EFS capture/cancellation, reciprocal workflow backup recovery, DEB/AppImage/NSIS launch and RPM identity/payload checks, and staging cleanup. Saving a paused queue reports a completed metadata job; only an executing batch maps paused/stopped states onto job status. Fedora/openSUSE native GUI RPM coverage remains a separate full-batch gate.
