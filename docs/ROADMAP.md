# Delivery sequence

Keep each loop reviewable: define one behavior, implement, run relevant tests, inspect results, update the handover and decisions. Milestones below are ordered by risk/dependency, not a promise of completion dates. No installer should imply unimplemented migration/encryption support.

| Order | Deliverable | Done means |
| --- | --- | --- |
| 0 | Audit, architecture, product flow, read-only planner | Source findings documented; runnable native prototype; deterministic comparison tests. **Initial slice implemented.** |
| 1 | Encryption and packaging feasibility | On Linux and Windows: create/unlock vault, write/read an authenticated test blob and encrypted database; demonstrate Git scratch data stays encrypted after forced termination; prove viable working-volume prerequisites; build minimal Tauri packages for each format. No real repository credentials needed. |
| 2 | Offline backup/restore vertical slice | Create `.rsbackup` with same-master-key recovery; restore into a new location; fail correctly on wrong key, corruption, truncation and malicious entries; stable versioned golden fixtures and disk-full recovery. |
| 3 | Single repository Git capture/restore | Local fixtures first; full non-shallow history, heads/tags, empty repos, LFS, wiki and submodule inventory; read-only preflight; ref/object verification; cancellation/restart. No destructive destination update. |
| 4 | First connected migration | GitHub.com -> GitLab Self-Managed using disposable test projects; explicit create and push, identity/scopes preflight, verified Git/LFS transfer, encrypted report and resumable steps. Reproduce legacy direction safely before expanding. |
| 5 | Metadata and provider matrix | Issues/comments/labels/milestones, then PR/MR evidence/reviews and releases/assets; archive + supported recreation; versioned capability tests for all four directions and enterprise endpoints. Report every gap. |
| 6 | Complete desktop workflow and bulk queue | Vault/instances/repository picker/plan/run/report/backup screens; accessible UI, virtualized lists, bounded pools, measured responsiveness, pause/retry/reconciliation. Build alongside core after milestone 1, without hiding incomplete behavior. |
| 7 | Release hardening | Install/uninstall and offline launch on supported distributions/Windows, signed packages, dependency/SBOM/license checks, backup review and restore drill; publish compatibility table and measured performance. |
| 8 | Update detection and one-way sync | Compare both instances to last verified baseline, detect divergence, no deletion propagation by default, user-reviewed plans and loop-safe identity mapping. Bidirectional automatic sync is a separate design. |

## Current baseline and next batch

[Alpha.8 installers](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.8) are published. The [signed-tag acceptance run](https://github.com/hrishi072/repo-stealer/actions/runs/44474717064) passed native Linux/Windows CLI and desktop, native/session SSH agent coverage, encrypted Git/LFS capture/restore, guarded personal migration, history/read-only reconciliation, guided LUKS/EFS setup, packages, reciprocal recovery and cleanup.

**Recommended alpha.9 batch:** [bulk capture and workflow reliability](ALPHA9-PLAN.md): record-aware library/picker fixes, encrypted connection profiles, read-only GitHub/GitLab repository discovery, a durable reviewed capture queue, and batch reports/readiness/platform hardening. Implement these as signed, tested increments, then release only when the full agreed batch and native acceptance gates are complete. The plan is not an implementation claim; no alpha.9 tag is created by planning it.

**Slice 1:** The [record-aware library/picker](RECORD-LIBRARY.md) is implemented with optional encrypted type metadata, explicit legacy/recovery inspection and backend filtering before pagination; [full native run 44509317354](https://github.com/hrishi072/repo-stealer/actions/runs/44509317354) passed Linux/Windows CLI, desktop, package and reciprocal recovery checks. Encrypted profiles and durable queues are accepted below; bounded discovery is also accepted below; next implement the remaining combined platform/readiness gates. Further performance benchmarking remains deferred at the user's request.

**2026-11-30 desktop increment:** The [redesign and explicit refresh workflows](UX-AND-REFRESH.md) passed [Full Linux/Windows acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/46412699695) on signed `aac71fa`: quiet home/grouped task navigation, three themes, immutable newer-source captures, read-only cross-provider comparisons, refresh-before-migration, sequential session refresh lists and individual bulk migration reviews. The encrypted workflow increment below supersedes the session refresh list. Discovery and remaining release gates stay open; no alpha.9 release.

**Encrypted workflows increment (accepted):** Settings now manages encrypted provider/instance profiles, and Refresh & bulk saves serial capture queues with durable intent/result evidence, explicit recovery review and same-key backup support. See [Connections and queues](CONNECTIONS-AND-QUEUES.md). This supersedes the session refresh list and passed [Full Linux/Windows acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/46475058049) on signed `d65c4af`; provider discovery and remaining batch release gates stay open.

**Bounded discovery (accepted):** [Read-only repository pages](DISCOVERY.md), current-page filtering, profile-bound identity/clone checks and reviewed HTTPS/SSH draft import passed [Full Linux/Windows acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/46488298667) on signed `d1ff005`. API tokens stay transient and separate from clone authentication. Remaining readiness/platform hardening and full-batch gates stay open; no alpha.9 release.

Existing destination protections, ephemeral credentials, strict TLS/SSH trust, one vault writer, encrypted staging and same-key recovery remain mandatory. Bulk destination writes, automatic resume/rollback and synchronization writes are separate milestones.

## Compatibility and release matrix

The current packaged baseline is x86_64, Ubuntu 22.04 for Linux builds and Windows Server 2022/MSVC for native Windows builds. Ship Linux DEB/RPM/AppImage and Windows NSIS setup EXE, plus CLI packages and SHA256SUMS. Git 2.48+ is a runtime prerequisite; supported Git working storage is ext4/XFS on LUKS or Windows EFS. Guided LUKS/EFS setup is implemented. Rust 1.88 is the declared minimum; the desktop build uses Node 24.

DEB/NSIS installation and extracted AppImage startup/version checks are native release gates. Desktop RPM identity/digests are checked, but Fedora/openSUSE GUI installation remains a coverage gap targeted by the alpha.9 plan. CLI RPM installation is tested separately. Current tests do not prove all distro/Windows versions, FUSE launch, ARM64/macOS support, Windows MSI or OS-signed installers. Source commits/version tags use the maintainer's SSH signature. Preserve Linux/Windows native tests, SSH/custom-CA/path coverage and reciprocal backup recovery throughout alpha.9.

## Assumptions still open

- "All platforms" currently means the requested Linux and Windows families; macOS and CPU expansion are later targets.
- Source access is authorized; the application migrates only what the account can read. Source repositories remain intact by default.
- Broader storage/filesystem and OS support needs native evidence beyond the current verified LUKS/EFS and package matrix.
- Commercial/open-source license and signing identity are undecided; no license grant or branding clearance has been assumed.
- User/organization identity mapping, historical PR fidelity and server feature availability are negotiated per instance/version, never assumed universal.


## Historical milestone records

The following entries describe their implementation stage at the time; pending statements are historical. Current release and next-batch status are above.

## 2026-11-08 storage increment

Milestone 2 core backup/restore behavior and ciphertext-only object storage are implemented using age. Milestone 1 remains partial: native package/portability CI is provided, but encrypted Git working volumes, indexed metadata and a Tauri shell are not implemented. CLI packages must not be described as desktop installers.

Published storage/backup alpha: https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.1 . Native Linux/Windows tests, both cross-OS restore directions and all requested CLI package formats passed the tagged release run. Next implementation remains encrypted Git working storage and local Git capture/restore.

## Local Git snapshot increment

Verified encrypted workspaces and local full-history snapshot capture/restore are implemented; native Linux/Windows acceptance and both cross-OS restores passed in https://github.com/hrishi072/repo-stealer/actions/runs/42488129629 . This covers reachable Git object history/refs and safe new bare restore, including empty/detached/SHA-256 repositories. LFS payloads, submodule repositories, wiki orchestration and remote provider transport remain separate work. Initial supported workspaces are Linux ext4/XFS on LUKS and Windows EFS; other storage configurations fail closed. See GIT-SNAPSHOTS.md.

After native acceptance, the next task is remote acquisition into verified encrypted workspaces plus explicit LFS/wiki/submodule inventory and transfer policy, before hosting metadata adapters.

## 2026-11-09 desktop increment

The first local desktop workflow is implemented: vault create/unlock/lock, verified workspace setup, local repository capture/restore, same-key backup/verification/recovery, paginated archive and real job phases. Native Linux/Windows workflow, DEB/AppImage/NSIS launch and RPM packaging/digest acceptance passed in run 42626327189; signed-tag publication repeats the complete matrix. This partially implements milestone 6; instance connections, remote migration, durable queueing and metadata screens remain future work. No benchmark or resumable-job claim is made.

Desktop [v0.1.0-alpha.3](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.3) is published. The [signed-tag acceptance and publication workflow](https://github.com/hrishi072/repo-stealer/actions/runs/42627291642) passed all native, portability, package and signature gates, then removed its temporary draft.

## 2026-11-10 HTTPS increment

Alpha.4 implements explicit HTTPS acquisition through the UI/CLI, transient username/token credentials, custom PEM CA trust, advertised ref/HEAD rechecks, authenticated remote provenance and bounded default-HEAD LFS/gitlink inventory. [Native acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/42791025283) passed both OSes, reciprocal remote backup/Git recovery, UI cancellation/report privacy and package checks. Wiki URLs remain explicit separate captures; external payload transfer, provider metadata and destination migration remain future work.

HTTPS capture [v0.1.0-alpha.4](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.4) is published after [signed-tag acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/42792675341). This completes the explicit read-only remote capture → encrypted snapshot → offline local restore slice. Destination migration and hosting metadata remain separate increments.

## Destination planning acceptance

Alpha.5 destination preflight/read-only plans passed the [complete native matrix](https://github.com/hrishi072/repo-stealer/actions/runs/42806187044) on Linux/Windows, including cloud endpoint binding, self-hosted GitHub/GitLab TLS fixtures, policy/identity/ref failure cases, real UI cancellation/lock privacy, fresh installer/version checks and reciprocal recovery. [Scope and limitations](MIGRATION-PLANS.md) remain explicit. This completed the read-only planning slice. The guarded new-private write increment below followed it; metadata transfer remains future work.

Guarded new-private migration acceptance passed in [run 42834823523](https://github.com/hrishi072/repo-stealer/actions/runs/42834823523) on Linux and Windows, including both native UI creation flows, exact review/confirmation, failure/race/no-retry cases, encrypted receipt recovery, all existing reciprocal recovery and fresh installer/version checks. See [guarded migration scope](GUARDED-MIGRATIONS.md). The [alpha.5 signed-tag workflow](https://github.com/hrishi072/repo-stealer/actions/runs/42837727670) subsequently passed all gates and [published the release](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.5).

The alpha.6 LFS slice is accepted with explicit all-history capture, offline same-key recovery and before-ref independent payload verification. See [scope and limits](GIT-LFS.md). Next after acceptance: improve measured throughput and reconciliation, then broader namespaces/credential types.

Encrypted LFS [v0.1.0-alpha.6 installers](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.6) are published after the [complete signed-tag release checks](https://github.com/hrishi072/repo-stealer/actions/runs/43170426846). Four desktop plus six CLI packages are available.

Bounded transfer acceptance: [run 43401806969](https://github.com/hrishi072/repo-stealer/actions/runs/43401806969); [controlled measurements and limitations](LFS-PERFORMANCE.md). All functional jobs passed; GitHub blocked cleanup on account billing/spending limits, and the draft was removed manually. The subsequent full retry [43408484923](https://github.com/hrishi072/repo-stealer/actions/runs/43408484923) passed including cleanup; the account worker block has cleared.
