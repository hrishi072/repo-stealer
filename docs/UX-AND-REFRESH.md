# Desktop redesign and source refresh (alpha.9)

The home screen is a starting point, not an inventory dashboard. It shows the next setup/capture action, a compact vault/storage status and three recent operations. Full paths, archive contents, hashes and destination controls live in their task screens. The design replaces stacked marketing panels, repeated shortcuts and metrics with one consistent navigation hierarchy.

| Location | Purpose |
| --- | --- |
| Home | Open/create a vault, finish storage setup, start a capture, see recent activity |
| Archive → Snapshots & records | Search, filter, restore or migrate typed encrypted records |
| Archive → Backups | Create, verify and recover same-key encrypted backups |
| Transfers → Refresh & bulk | Capture newer source versions or prepare a list of migrations |
| Transfers → Compare | Compare archived/current source branches and tags with a destination |
| Transfers → Migrate | Refresh optionally, prepare, review and execute a new-private migration |
| Transfers → History | Inspect durable encrypted receipts and destination observations |
| Activity | Current operation, cancellation and recent session results |
| Settings | Appearance, encrypted connection profiles, storage requirements and capture boundaries |

Light, dark and AMOLED use the same semantic color tokens for chrome, forms, pickers, notices and dialogs. AMOLED uses a pure black canvas and sidebar. Theme controls are available in the header and Settings. The initial theme follows the OS preference; an explicit choice lasts for the current app session. No repository details or credentials are saved in browser preferences. Interface text uses a system sans-serif stack; bundled JetBrains Mono remains for paths and object IDs. Layout supports the existing Linux/Windows desktop baseline and narrow/short windows, visible keyboard focus and reduced motion.

## Refresh encrypted archives

In **Transfers → Refresh & bulk → Refresh archives**, compose local, HTTPS or SSH sources with unique new snapshot names, then save an encrypted queue of up to 100 entries. Optional HTTPS connection profiles retain provider and instance metadata; credentials stay transient. Review a saved queue explicitly and supply fresh credentials and SSH trust before starting. See [Connections and queues](CONNECTIONS-AND-QUEUES.md) for journal, recovery and CLI details.

The Rust worker owns the serial queue, persists each capture intent before work and binds completed snapshots by object ID, hash and size. Pause lets the claimed capture finish; stop cancels its owned job. Failures stop the batch. Interrupted attempts require review and a new attempt; they never auto-start or silently adopt a same-name snapshot. Saved metadata and outcomes travel in same-key backups. Unsaved source drafts and run credentials clear on lock or restart.

Existing streaming capture, encrypted working storage and immutable publication remain authoritative. Each attempt captures complete reachable history into a new encrypted record; prior snapshots remain recoverable. This is a full capture of newer source state, without incremental pack reuse, scheduling, byte-level resume or existing-destination writes. Local and HTTPS sources can include all-history LFS; SSH LFS remains unsupported.

## Compare GitHub and GitLab

**Transfers → Compare** accepts an archived snapshot or **Capture current source before comparing**. For example, capture a GitHub HTTPS source, select GitLab as the destination provider, and enter its canonical repository path. Cloud and self-hosted destination adapters keep their existing origin, prefix, TLS, identity and policy checks. Source and destination credentials are separate; source tokens never become destination tokens.

The fresh-source option completes an encrypted capture before preparing the destination comparison. Source failure/cancellation prevents the next job. The ref table shows source/destination object IDs and create/update/delete/conflict candidates, with filtering and pagination. Counts and differing IDs describe portable branches/tags; they do not prove ancestry, full provider metadata equality or renewed LFS payload verification. An inaccessible destination remains unavailable, never implicitly empty. Neither host is modified; the only durable local effect is the explicit new source snapshot.

## Refresh while migrating and bulk migration

**Refresh from source before preparing migration** creates a new snapshot and binds the new plan to that capture's name/hash. It does not silently change an already reviewed plan or catch changes made after the capture. Review the plan and enter the exact destination confirmation before execution. For changes made later, prepare a fresh capture/plan explicitly.

**Bulk migration** maintains up to 100 source/destination rows for this session. Choose a Git snapshot, provider, optional self-hosted instance and a new personal-namespace repository path for each. **Review** opens the existing guarded composer with that row's destination fixed. Each row requires its own plan, token, expiry and exact confirmation. Submission is tracked by operation ID; only a matching verified backend result marks a row verified. Failed/uncertain/submitted attempts are never retried automatically; inspect Activity and encrypted History. The list is not an unattended multi-destination executor.

Existing destinations are still refused. No existing-repository updates, force sync, bidirectional writes, automatic adoption/deletion, organization/group creation or credential persistence is added. These boundaries follow the selected first-version scope: preview differences and refresh archives. Encrypted migration plans/receipts and captured snapshots continue to travel in same-key backups, while the temporary bulk migration list remains session-only.

Multi-step dispatch supplies the expected vault path. The Rust engine checks it under the same mutex that reserves the next job, closing the gap between a UI status read and dispatch after a vault change. Existing callers without a binding retain their current API contract. Lock clears source selections and transient batch state; no new database or critical vault/backup format is introduced.

## Verification and preview

Archive searches and snapshot suggestions hide previous results immediately when the query, page, vault or relevant job state changes; old rows cannot be acted on during a pending replacement request. Archive load failures show an explicit retry.

Browser regressions cover navigation, all three themes, short/narrow windows, token separation, sequential refresh success/failure/stop, source-before-plan ordering, failed-refresh suppression, per-row migration review/results and lock privacy. Native fixtures exercise themes, refreshed source commits, bulk captures and full-history restore, fresh-source GitLab comparison and fresh-source migration preparation on both webviews. [Full Linux/Windows acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/46412699695) passed on SSH-signed source `aac71fadd476bd432f3b91ad3df2a5607487294c`, including 36 browser tests per OS, both native webviews, CLI/storage/Git/SSH/HTTPS/LFS/provider suites, installer checks, reciprocal recovery and cleanup. Linux completed exact refreshed-card restore equality after portable native select/scroll/identity handling in the fixture. This accepts this increment, not the remaining alpha.9 batch.

Browser-only home previews (no local operations): [light](screenshots/desktop-home-alpha9-light.png), [dark](screenshots/desktop-home-alpha9-dark.png), [AMOLED](screenshots/desktop-home-alpha9-amoled.png).

Four CI-built test installers are retained locally under ignored `dist-desktop/preview-aac71fa/`, with `BUILD.json` provenance and `SHA256SUMS`. Every file matched the corresponding GitHub asset digest. These are unreleased previews for Linux x86_64 DEB/RPM/AppImage and Windows x86_64 NSIS; they are historical preview packages.

The encrypted profile and durable refresh queue increment supersedes the original session refresh list described by the acceptance run above. The increment passed [Full Linux/Windows acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/46475058049) on signed `d65c4af`. The combined batch passed [full native acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/46649268471); see [the release audit](ALPHA9-RELEASE-AUDIT.md) for publication evidence.
