# Alpha.10 batch: guarded sync and recovery confidence

Status: implementation in progress; **no alpha.10 release**. Alpha.9 remains the published download. Start with the read-only ancestry planner; every subsequent write capability needs its own reviewed implementation and acceptance. Track work on the [delivery board](https://github.com/users/hrishi072/projects/4/views/2), milestone `v0.1.0-alpha.10`.

| Order | Slice | Acceptance boundary |
| --- | --- | --- |
| 1 | Read-only verified ancestry planner | Restore/verify archived source offline; read provider identity/policies and full destination history in OS-verified encrypted temporary storage; classify actual branches/tags; recheck destination identity/refs. CLI and Compare UI; no remote or vault writes. |
| 2 | Guarded existing-private-personal sync | Explicit one-way selection of new refs/fast-forward branches; exact identities/OIDs, fresh review, atomic refs and exact leases; no policy bypass, deletion, tag replacement, divergent overwrite, settings/default-branch changes or automatic CI suppression. |
| 3 | Encrypted destination checkpoints | Verified pre-sync history and recovery instructions, with safe reuse only for matching fresh observations; no automatic rollback. |
| 4 | LFS fidelity | Reuse bounded HTTPS transfers; verify historical payloads before refs and record incomplete uploads honestly. Git ref atomicity cannot cover LFS/CI or multiple repositories. |
| 5 | Durable bulk sync | Serial per-repository reviewed plans and immutable encrypted receipts; owned pause/cancel/stop-and-lock, explicit interrupted-outcome inspection; no blind retries/resume. |
| 6 | UX and platform hardening | Reproduce and fix stale-plan/credential/progress/keyboard/interruption issues; retain Windows EFS/native SSH and Linux LUKS/space/permission safety. |
| 7 | Full-batch release | All slices accepted together; both native OS CLI/desktops, Fedora/openSUSE RPM, DEB/extracted AppImage/NSIS, golden/cross-OS recovery; current docs and signed commits/tag; tagged matrix, ten exact packages, independent downloaded hashes and cleanup. |

No per-fix release. Automatic bidirectional merging, destructive mirroring, scheduled unattended writes, issue/PR metadata, organization/group creation and automatic rollback remain outside this batch. Provider/server protections remain authoritative; no observation report grants write authorization. The current slice cannot update any existing repository, even when it reports a fast-forward candidate.

## Slice 1 implementation

See [ancestry planner behavior](ANCESTRY-PLANNER.md). The existing lightweight hash/ref preview remains the default. Full-history graph analysis is explicit because it needs destination download time and encrypted disk space. Reuse the existing migration/provider preflight, shared sanitized/cancellable Git runner, full snapshot restore/verification and session lifecycle. No new dependency, persistence schema, database or backup format is introduced.

Source and destination graphs must be complete and compatible. Failed object reads are errors, never proof of unrelated history. A fixed 512 combined branch/tag limit bounds per-ref Git queries. Reports stay in memory and clear on lock; tokens and raw provider/Git diagnostics are not stored. API/Git observations are not a globally atomic view, can change after return and never authorize sync execution.

## Current evidence

Local real Git classification tests cover SHA-1/SHA-256, shared/divergent/unrelated history, destination-ahead, new/unchanged refs, annotated tag conflicts, invalid/missing objects, cancellation and limits, without ref mutation. Browser coverage exercises opt-in dispatch, same-observation-time row refresh, credential clearing, no execution control and lock reset. Native provider/desktop fixtures add actual history downloads, GitHub/prefixed GitLab paths, failed fetch, final-observation races, byte-identical vault preservation, destination inventory and encrypted cleanup. Full native acceptance remains pending until CI passes; implementation alone does not accept the slice or the batch.

## Tickets

- [#8](https://github.com/hrishi072/repo-stealer/issues/8): guarded-sync design boundaries.
- [#9](https://github.com/hrishi072/repo-stealer/issues/9): read-only ancestry planner (current slice).
- [#10](https://github.com/hrishi072/repo-stealer/issues/10): guarded existing-repository updates.
- [#11](https://github.com/hrishi072/repo-stealer/issues/11): encrypted destination checkpoints.
- [#12](https://github.com/hrishi072/repo-stealer/issues/12): LFS fidelity.
- [#13](https://github.com/hrishi072/repo-stealer/issues/13): durable bulk sync.
- [#14](https://github.com/hrishi072/repo-stealer/issues/14): UX/platform hardening.
- [#15](https://github.com/hrishi072/repo-stealer/issues/15): full-batch release gate.
