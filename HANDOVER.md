# Handover

Sections are chronological milestone records, newest first; earlier pending statements describe their historical stage.

## 2026-11-30 — read-only discovery in progress

**Direction:** Continue alpha.9 with the next agreed slice, read-only GitHub/GitLab discovery, preserving Linux/Windows, signed commits/docs and the full-batch release hold.

**Implementation:** Reuse the existing bounded cancellable HTTPS client. Fixed membership API routes, profile revision/origin/prefix binding, 50 rows/page and 100-page limit, strict continuation checks, safe canonical clone URLs/IDs, separate SSH trust and credential-free selected queue drafts. CLI `workflows apply` adds `discover`; desktop adds a collapsed browser inside Refresh archives. No storage-format change or destination writes. See [behavior, CLI and limitations](docs/DISCOVERY.md).

**Validation:** New Rust/browser/TLS fixtures and native profile → discovery → reviewed saved queue coverage are integrated. Continue local checks and full native CI to acceptance before recording a tested signed source. Discovery results are transient; only explicit queue saves persist. Account-wide search/installation-token enumeration are separate extensions. Remaining readiness/platform and full-batch release gates stay open; alpha.8 remains published.

## 2026-11-30 — encrypted profiles and durable queues accepted

**Direction:** Implement encrypted connection profiles and durable bulk refresh queues, retain Linux/Windows, update docs and push signed commits. Hold alpha.9 until the full batch passes.

**Implementation:** New shared workflow crate; schema-1 immutable encrypted profile revisions/tombstones and queue intent/results inside unchanged vault/backup objects. Strict latest-record identity/revision/hash handling, no fallback, exact profile origin/prefix bindings, per-attempt transient credentials/trust, sequential Rust worker, pause/owned cancellation/drain-before-lock, new reviewed attempts after ambiguous publication. CLI `workflows` commands and desktop Settings/Transfers integration are implemented and accepted. Migration connection selection clears credentials/supersedes prior review. See [formats, behavior and limits](docs/CONNECTIONS-AND-QUEUES.md).

**Validation:** [Full Linux/Windows acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/46475058049) passed on SSH-signed `d65c4af4d567a240ec772201f877a84274153cb1`: release-mode Rust suites, 42 browser regressions per OS, real WebKitGTK/WebView2, encrypted CLI profile/queue/cancellation tests, golden interrupted recovery, independent Git restore equality, reciprocal backup recovery, installer checks and staging cleanup. Published alpha.8 also verifies the schema-1 fixture and its restored vault. Signed implementation `e19ce86`, fixture correction `feefa19` and engine fix `d65c4af` are pushed. Native acceptance caught a wrong fixture request-log attribute and a real save-job status bug; creation now completes its job while the saved queue remains paused/pending, covered by an engine regression. No automatic execution or secret persistence was added.

**Next:** Read-only provider discovery (slice 3), remaining readiness/platform hardening and full-batch release gates. Slices 2 and 4 and durable per-item evidence are accepted; this is not full alpha.9 readiness. Alpha.8 remains published; no alpha.9 tag/release.

## 2026-11-30 — desktop redesign and explicit refresh workflows

**Direction:** Quiet homepage and professional task hierarchy; light/dark/AMOLED; newer-source archive captures, source refresh before migration, visible cross-provider differences and bulk options. User chose read-only differences plus archive refresh, preserving existing destinations.

**Implementation:** Home/Archive/Transfers/Activity with Settings below; archive backups and transfer compare/migrate/history as local tabs. Shared semantic theme tokens cover all screens. New source form and single-writer orchestration reuse existing local/HTTPS/SSH capture and guarded destination planning; immutable snapshots are preserved. Sequential session refresh lists stop on failure/cancel and clear credentials. Bulk migration lists require separate reviewed plans/confirmation and track results by operation ID. Optional expected-vault IPC is checked atomically by the engine. No profiles, durable queue, existing-destination writes or critical format change. See [scope, navigation and limits](docs/UX-AND-REFRESH.md).

**Validation:** Browser and focused engine coverage added; native scripts updated for Linux/Windows themes, refreshed commit capture/restore, fresh-source compare/migration preparation and existing encryption/privacy/SSH/provider regressions. [Full Linux/Windows acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/46412699695) passed on SSH-signed `aac71fadd476bd432f3b91ad3df2a5607487294c`, including 36 browser regressions per OS, real WebKitGTK/WebView2, CLI/storage/Git/SSH/HTTPS/LFS/provider/history suites, desktop/CLI packages, reciprocal recovery and cleanup. Signed implementation/follow-up commits `b31c749`, `f56b443`, `47cbf51` and `aac71fa` are pushed. The native fixtures use control-change events and exact card identity/scrolling; full restore inventory assertions remain passing. Four CI preview installers are retained under ignored `dist-desktop/preview-aac71fa/`, independently matched to GitHub asset digests with provenance/checksums. No alpha.9 release until the full batch is ready.

## 2026-11-19 — alpha.9 record-library slice accepted

**Scope:** First batch slice only: backend record types, Git-only source picking, type-aware card/table actions and filtered counts/pagination. Development version is alpha.9 across Cargo/npm/Tauri/locks; no alpha.9 tag or release. Profiles, discovery, queue and remaining hardening/release gates stay pending.

**Persistence decision:** Optional age-encrypted `data/record-types.age`, schema 1, binds types to object ID/hash/size; no catalog/object/Git/backup format change. Trusted producers annotate new Git/migration records. Legacy/imported/recovered records stay unknown until explicit cancellable whole-object inspection, retaining bounded metadata and discarding payload plaintext in memory. The cache is omitted from backups to preserve alpha.8 compatibility and rebuilt after recovery. Cache write failure never misreports a committed capture as failed. Full Git/LFS validation still gates operations. See [record-library behavior](docs/RECORD-LIBRARY.md) and the recorded decision.

**Implementation:** New internal shared library service for CLI/desktop, `vault records` and `vault inspect-records`, typed metadata from Git/migration writers, no name-prefix routing, snapshot filtering before pagination, explicit inspection action and refresh after job completion. Unknown/unreadable/orphan records stay visible without inappropriate Git/history actions. No new external dependency or GUI dependency in CLI.

**Local checks:** Workspace tests (45 passed; privileged UDisks2 test excluded locally), Clippy, formatting, UI production build, all 25 browser regressions and fixture syntax checks pass. Golden mixed-record backup and native/cross-OS fixtures were added. A published alpha.8 Linux CLI verified the fixture, read the cache-bearing alpha.9 vault and exported a backup restored/reindexed by alpha.9.

**Native acceptance:** [Full native run 44509317354](https://github.com/hrishi072/repo-stealer/actions/runs/44509317354) passed on signed `6083fb0`, covering native Linux/Windows CLI and real desktop workflows, 25 browser tests per OS, package checks and reciprocal recovery. The first run exposed a Windows staging-cleanup failure consistent with diagnostic-observer interference; the observer is now Linux-only, with strict cleanup assertions retained and passing on both platforms. CI cleanup passed and the temporary staging draft is absent. Signed implementation commits `65ded47` and `6083fb0` are pushed. Next: encrypted connection profiles, then discovery and queue/results; no alpha.9 release until the entire batch passes.

## 2026-11-19 — alpha.9 batch proposal recorded

**User direction:** Suggest a combined alpha.9 feature/fix batch, keep Linux/Windows working, update docs and push signed commits; release only when the full batch is ready. This task records a proposal; implementation and release gates remain open.

**Recommendation:** [Bulk capture and workflow reliability](docs/ALPHA9-PLAN.md): (1) record-aware library/snapshot-picker fix, (2) encrypted connection profiles without stored credentials/trust approval, (3) read-only paginated GitHub/GitLab cloud/self-hosted repository discovery, (4) durable reviewed multi-repository capture queue with one active repository, and (5) encrypted results/readiness/platform hardening. Queue recovery never auto-runs; pause/cancel and immutable evidence must preserve completed snapshots and existing-destination protection. Windows agent/service and Linux session-agent regressions remain mandatory.

**First task/evidence:** `SnapshotPicker.tsx` uses generic `listItems`; `Engine.items` exposes names/sizes/hashes for all vault entries, and generic table rows offer Restore Git. Add authenticated record-kind/index filtering bound to entry ID/hash, with conservative unknown/legacy behavior and full validation at use, before profiles/queue records expand the catalog. Other path, queue-race, permissions/space and lock issues are hardening targets until reproduced, not asserted existing bugs.

**Docs:** Updated the roadmap's stale current-release/next-task and platform claims while labeling old milestone notes historical. Clarified current architecture versus proposed scheduling. Added explicit batch completion/native Linux+Windows/package/cross-OS backup release gates; retained the GUI RPM install-coverage gap. Alpha.8 remains published; no version bump, alpha.9 tag or installer was made. Next implementation starts with slice 1 when the batch is taken up.

## 2026-11-19 — published native-agent alpha.8

**Release:** Signed [v0.1.0-alpha.8](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.8) was published from `c15875a3c29b14e57308bb885b88bd22bd6e4ef7` at 2026-11-19T06:57:32Z. Four desktop installers (Linux x86_64 DEB/RPM/AppImage and Windows x86_64 NSIS), six CLI packages and SHA256SUMS are available.

**Acceptance:** The [signed-tag run](https://github.com/hrishi072/repo-stealer/actions/runs/44474717064) passed the full Linux/Windows matrix, including native CLI and WebKitGTK/WebView2 agent capture/restore, host rejection, unavailable/unloaded identity, invalid inherited socket, stopped Windows service and cancellation/timeout cases. Quality/minimum Rust, 23 browser tests per OS, guided LUKS/EFS setup, all existing Git/HTTPS/LFS/provider/history suites, fresh desktop/CLI installer/version checks, reciprocal recovery, signature/version verification, publication and cleanup passed. Windows fixtures remove only generated keys and restore original service settings/baseline identities; the application adds no service/key management.

**Verification:** All four desktop and six CLI packages were downloaded into ignored `dist/releases/v0.1.0-alpha.8/` and independently matched the published SHA256SUMS. The temporary staging draft is absent. Source commits/tag are SSH-signed; installers are not OS code-signed. Desktop RPM distribution installation remains untested. Vault/snapshot and same-key backup formats are unchanged; SSH-origin snapshots still require alpha.7 readers and LFS v3 requires alpha.6.

**Future cadence:** Per user direction, batch multiple related features and bug fixes into subsequent milestone releases. Routine work lands as signed/tested main-source increments; publish installers when explicitly requested. This alpha.8 release completed the already-requested agent-fix delivery.

## 2026-11-19 — alpha.8 release preparation

**User direction:** Release alpha.8 with the native Windows agent fixes. For subsequent releases, batch multiple features and bug fixes into a milestone rather than releasing every small change. Routine work remains signed/tested main-source increments until a release is explicitly requested.

**Candidate:** Version `0.1.0-alpha.8` is aligned across Cargo/npm/Tauri and lockfiles. Source includes agent endpoint binding and generated-identity CLI/native UI coverage accepted in run 44471044085 on signed `f906a38`. Release notes preserve supported platforms/credentials, no-existing-destination protection and unchanged snapshot/same-key backup formats. Local root/desktop formatting, workspace Clippy, 41 release-mode Rust tests, frontend production build, 23 browser tests and fixture syntax checks passed; the privileged UDisks2 test is run in native CI. The signed-tag release matrix remains mandatory; alpha.7 remains published at this preparation stage.

## 2026-11-19 — native Windows agent follow-up accepted

**Scope:** Add native Windows OpenSSH service authentication coverage through the CLI and real desktop, retaining Linux's isolated-agent path. This is an unreleased follow-up to published alpha.7; no tag/installer release is requested here.

**Fix:** Windows agent mode now explicitly selects `\\.\pipe\openssh-ssh-agent`, so inherited Git Bash/WSL/custom `SSH_AUTH_SOCK` values cannot redirect it. Linux continues to use the selected session socket. Explicit-key mode still disables the agent. No service-start, key-loading, SSH configuration or credential persistence was added to the application.

**Acceptance additions:** The fixture loads only generated keys through ssh-add stdin, hides the original synthetic private-key path during agent capture, restores full Git history offline, rejects a wrong/changed host before offering credentials, refuses missing/unloaded identities and a stopped Windows service, and checks no-overwrite, private-key-mode isolation, timeout/cancellation cleanup and no failed snapshot publication. Native GUI processes start with an intentionally invalid inherited Windows socket. Windows service operations are guarded to disposable GitHub-hosted runners; normal/error context cleanup restores the original service status/startup type and baseline identities, removing only the fixture key. Linux starts/stops a separate agent and restores the original test-process environment.

**Local validation:** Linux fixture load/remove/environment restoration, 22 Git crate tests, workspace Clippy and Python syntax checks passed. [Full acceptance run 44471044085](https://github.com/hrishi072/repo-stealer/actions/runs/44471044085) passed on signed `f906a381d750b755258d91d7135d8c3cbb48ec02`: quality/minimum Rust, native CLI and WebKitGTK/WebView2 agent workflows, 23 browser tests per OS, existing Git/HTTPS/LFS/provider/history/setup suites, desktop/CLI package checks, reciprocal recovery and cleanup. Both OSes passed agent-only capture/restore, strict host checks, missing/unloaded identities and cleanup. Windows additionally passed poisoned inherited-socket and stopped-service cases, with original service settings/identities restored. The temporary staging draft is absent. Signed implementation and acceptance docs are pushed on main as an unreleased follow-up; published alpha.7 remains the earlier immutable release.

## 2026-11-19 — published SSH and guided desktop alpha.7

**Release:** Signed [v0.1.0-alpha.7](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.7) was published from `aa8ac055b6d9c53b0cc8305c5331760fa977bee5` at 2026-11-19T06:05:59Z. Four Linux/Windows desktop installers (DEB/RPM/AppImage and NSIS setup EXE), six CLI packages and SHA256SUMS are available. Source commits/tag are SSH-signed; installers are not OS code-signed.

**Acceptance:** [Main run 44466633504](https://github.com/hrishi072/repo-stealer/actions/runs/44466633504) passed on `d494ba2`, then the [signed-tag run 44468237276](https://github.com/hrishi072/repo-stealer/actions/runs/44468237276) repeated and passed the full quality/minimum-Rust, native Linux/Windows CLI and WebKitGTK/WebView2 desktop, 23 browser tests per OS, guided LUKS/EFS setup, SSH/HTTPS/Git/LFS/provider/history suites, installed desktop/CLI package checks and reciprocal vault/Git/HTTPS/LFS recovery matrix. Signature/version verification, publication and staging cleanup passed. Both runs' temporary drafts are absent.

**SSH fixes/scope:** Native Windows OpenSSH now receives its required `ProgramData` runtime environment for capture and public host discovery. Staged private keys have protected current-user ACLs and explicit EFS creation verified before key bytes. Host pinning, isolated configuration, no prompts/forwarding, no-overwrite and process-tree cancellation remain mandatory. Both OSes passed key-file capture/discovery/cancellation/offline restore; Linux also tests an isolated agent. Native Windows agent authentication and Fedora/openSUSE desktop RPM installation remain untested by this matrix.

**Verification/compatibility:** All ten published packages were downloaded into ignored `dist/releases/v0.1.0-alpha.7/` and independently matched SHA256SUMS. An interrupted local network transfer was retried only for incomplete files before verification. SSH-origin snapshots require alpha.7 readers; existing local/HTTPS/LFS snapshots and same-key backup recovery remain supported. Release notes include guided storage/library/history/reconciliation, bounded LFS transfers and prompt HTTP cancellation. No existing-destination writes, automatic retry/resume/rollback or sync writes were added.

**Next:** User testing of the published GUI and SSH onboarding; extend native Windows agent coverage before claiming that path is integration-tested. Broader namespaces/credentials and synchronization remain separate increments.

## 2026-11-19 — SSH alpha.7 accepted for release

**Scope:** Finish native Linux/Windows SSH capture and publish signed alpha.7 only after the complete acceptance and tagged release matrices. Actions runner allocation is working again. Linux SSH and native desktop/installer checks passed in run 44464753915; Windows capture failed before authentication and host discovery returned no usable key, so publication remains gated.

**Changes:** SSH failures expose bounded fixed hints without echoing arbitrary paths, credentials or server diagnostics. Windows staged keys request EFS explicitly and verify encryption before key bytes, retaining a protected current-user-only ACL and no-replace creation. Disposable fixture diagnostics inspect transient Git output only, never staged keys/configuration; public host discovery has a separate unauthenticated probe. Existing host pinning, no user-config/known_hosts changes, no forwarding/prompts and encrypted staging remain mandatory. Release notes include the accumulated guided storage/library/history/reconciliation and HTTP cancellation changes.

**Root cause:** The native Windows OpenSSH runtime requires `ProgramData` before command startup. Both sanitized subprocess environments omitted it; they now share an explicit OS-runtime allowlist that retains it without restoring inherited Git/SSH configuration or credentials. Native acceptance of this correction passed in the full run below.

**Local checks:** Both formatting scopes, workspace Clippy, 40 release-mode Rust tests and 23 browser tests plus production frontend build passed. One root/UDisks2 test is intentionally ignored locally and runs against the real service in native CI. Native acceptance followed in [run 44466633504](https://github.com/hrishi072/repo-stealer/actions/runs/44466633504) on signed source `d494ba263319360e54fdc5769399cdf9b27c50c6`: quality/minimum Rust, Linux/Windows engine and SSH host pinning/key authentication/offline restore, 23 browser tests per OS, native WebKitGTK/WebView2 SSH discovery/capture/cancellation/restore, guided encrypted setup, provider/LFS/history suites, installed DEB/NSIS and extracted AppImage checks, RPM packaging/digests, reciprocal vault/Git/HTTPS/LFS recovery and cleanup all passed. A signed alpha.7 tag will repeat the full release matrix before publication.

## 2026-11-14 — desktop usability refresh installed and accepted

**User direction:** Feature development and a usable native GUI take priority over further performance benchmarking. No new benchmark work was added.

**GUI:** A redesigned mint/dark home screen provides direct setup/capture/migration/backup actions, an illustrated private-vault panel and clearer status hierarchy. Repository cards expose restore/migrate actions; selecting Migrate carries the archived source into the destination form. A searchable, paginated snapshot picker replaces the need to remember names in both migration screens, while manual entry remains available and backend validation remains authoritative. Capture starts with source selection and suggests an editable timestamped snapshot name. The table remains available for detailed archive metadata. Migration record names are presentation hints, never write authorization or proof of snapshot validity.

**Privacy:** Archive cards and snapshot suggestions are gated on vault unlock. Lock clears the selected source and picker data, including asynchronous result cancellation. No browser preferences or credential persistence was added. Existing encryption, exact review/confirmation, backend validation and cancellation gates remain mandatory.

**Validation:** Production frontend build and all 17 browser regressions pass, covering card actions, source preselection, snapshot browsing, lock privacy, custom-name preservation and minimum-window layout. Native Linux/Windows flows now exercise the new home, card and picker actions. Signed commit `7d168f8` passed [full acceptance run 43587289308](https://github.com/hrishi072/repo-stealer/actions/runs/43587289308): native Linux/Windows CLI and real WebKitGTK/WebView2 GUI, card restore/migrate, source preselection/picker, installers, reciprocal recovery and cleanup. A browser-only visual preview is saved in `docs/screenshots/desktop-home-alpha7.jpg`; it is clearly marked as a preview and cannot perform local operations.

**Delivery:** Native build dependencies were installed from the system package repositories on the developer's openSUSE machine so a real desktop binary/installer can be delivered for direct testing. Local native compilation completed successfully. The CI-tested Linux DEB/RPM/AppImage and Windows setup EXE were downloaded before staging cleanup into ignored `dist-desktop/preview-7d168f8/`, with local SHA256SUMS and BUILD.json provenance. The RPM was installed on this openSUSE machine, its installed-file integrity verified with `rpm -V`, and `/usr/bin/repo-stealer-desktop` launched successfully; the application-menu name is **Repo Stealer**. Local AppImage packaging hit tool-download stalls, so the tested CI packages are the delivered installers and the unused local toolchain was stopped. Vault create/backup operations work without a Git workspace; actual Git capture/migration still requires verified ext4/XFS-on-LUKS (Linux) or EFS (Windows). No encryption bypass or automatic disk formatting was introduced.

**Next:** User GUI testing and feedback on onboarding/library/migration flows. Performance benchmark work remains deferred. No new release tag was published; the locally installed alpha.7 preview is distinct from published alpha.6 installers.

## 2026-11-13 — LFS HTTP cancellation accepted

**Development:** LFS Batch and Basic requests now use cancellable async header/body waits behind the existing synchronous transfer service. A single pinned future survives 25 ms polls without retrying or restarting the original deadline. Each request owns its client/runtime so shutting down one worker cannot terminate a pooled connection used by another. Uploads read at most 64 KiB at a time on that runtime; there are no detached file-I/O tasks. Request/response/runtime teardown releases streaming readers before the scoped worker joins and encrypted staging cleanup proceeds. Existing four-worker bounds, serial batches, pre-write encryption checks, size/SHA-256 checks, origin/credential policy, TLS and no-retry/no-redirect behavior remain mandatory.

**Cancellation boundary:** Batch headers/JSON bodies, object headers/bodies, upload backpressure and verification callbacks are interruptible. Local OS filesystem/name-resolution work remains outside a strict latency guarantee. Uploaded bytes or completed remote effects may remain after cancellation; migrations keep immutable intent, consumed plans and cancelled-needs-attention receipts, and do not publish Git refs after incomplete LFS work. No automatic retry, resume, adoption or rollback was added.

**Validation:** Local workspace tests and four transport socket regressions pass, including cancellation under 500 ms in controlled stalls, sibling-stop distinction, slow successful bodies, unchanged deadlines, bounded upload buffering, early responses and upload-reader release before return. Frontend build and all 13 browser tests pass; formatting/Clippy and fixture syntax checks pass. Native desktop fixtures now assert cancellation within two seconds for four-second Batch header/body, object header/body, upload and verification stalls, including no snapshot/Git-ref publication and needs-attention receipts. Signed commit `1a5baad` passed [full acceptance run 43421991963](https://github.com/hrishi072/repo-stealer/actions/runs/43421991963): minimum Rust/quality, native CLI, real WebKitGTK/WebView2 workflows, browser tests, installed packages, reciprocal recovery and cleanup on Linux/Windows. GitHub verified the signature, and the temporary staging draft is absent.

**Measurements:** With four-second injected TLS stalls, one native sample per stage measured 0.47–1.20 s on Linux and 0.68–0.69 s on Windows from clicking Cancel to observed job completion. Batch/object captures published no snapshot; upload/verify cancellation left cancelled-needs-attention with zero Git pushes. This includes UI/driver polling and is not a production-network latency guarantee. [Raw samples and methodology](docs/LFS-PERFORMANCE.md#2026-11-13--prompt-http-cancellation).

**Next:** Measure representative real-link throughput/cancellation before broader provider/credential support. All requested CI gates passed on the first pushed implementation. Alpha.6 remains the published installer release; no new tag/release was created.

## 2026-11-13 — provider API cancellation accepted

**Development:** Provider API requests now run on an owned async runtime behind the existing synchronous service interface. A single pinned request/body future survives 25 ms cancellation polls; cancellation drops the wait, with no retries and no shorter valid-request deadline. Header waits, successful JSON bodies and the narrowly classified ruleset error body are interruptible. HTTPS-only transport, certificate checks, selected origins, no redirects/proxies/retries, sensitive authorization headers and bounded response normalization are retained. Both workspace and standalone desktop lockfiles include the direct runtime dependency.

**Mutation boundary:** Cancellation after a mutation starts can leave an unknown remote outcome. Existing immutable intent/checkpoint/one-shot-plan rules remain mandatory; no retry, adoption, rollback or resume was added. This increment covers provider APIs only. Git keeps process-tree cancellation; LFS Batch/Basic HTTP still has its existing blocking request-timeout boundary, so promptly interruptible LFS transport remains separate work.

**Validation:** The 31-test local workspace run and the final six-test migration-library run passed, including real loopback-socket cancellation during headers, partial bodies and uncertain POST waits (controlled assertion under 500 ms), slow-successful wait preservation, unchanged request deadlines and pre-cancelled flags (32 total workspace tests after the added deadline regression). Clippy, formatting and Python fixture syntax checks passed. The native desktop TLS fixture now measures cancellation of four-second API header/body stalls within two seconds on each OS. Signed commit `ebf30f8` passed [full native acceptance run 43419501257](https://github.com/hrishi072/repo-stealer/actions/runs/43419501257): quality/minimum Rust, all 32 Rust tests and 13 browser tests, both native CLI and real desktop workflows, installed packages, reciprocal recovery and staging cleanup. The two-second TLS header/body cancellation assertions passed on Linux and Windows. GitHub verified the commit signature, and the temporary staging release is absent. A nondeterministic history-page assertion was replaced by an exact recovered-receipt comparison.

**Next:** Promptly interruptible LFS Batch/Basic transfer waits with bounded streaming and joined-worker cleanup; retain all current TLS, integrity and uncertain-mutation boundaries. Both requested CI runs completed successfully. No release tag or installer publication was requested by this task.

## 2026-11-13 — migration history and read-only reconciliation accepted

**Worker recovery:** The existing full acceptance run [43408484923](https://github.com/hrishi072/repo-stealer/actions/runs/43408484923), retried at 10:34 UTC, completed successfully including cleanup. This accepts the previously pushed alpha.7 baseline; it does not validate the new local changes below. No billing settings were changed here.

**Development:** Added a paginated Migration history page and CLI `migration history`, `inspect` and `reconcile`. Plans and bounded typed receipt records are recovered directly from the encrypted vault after restart or same-key backup recovery. Interrupted executions remain needs-attention; unavailable/corrupt records remain visible as unreadable. Lifecycle ordering is independent of equal receipt timestamps. Lock clears selected history and observations.

**Observation boundary:** Reconciliation binds destination access to the saved plan and durable repository ID, checks existing private/owner/marker/automation safeguards before Git access, and compares two API/ref observations with recorded heads/tags/default. Missing durable ID is reported without contacting/adopting a destination. Reports are immutable encrypted vault entries, with ten recent observations shown and at most 200 ref differences rendered alongside the full discrepancy count. Matching refs never rewrite the original execution result or claim renewed object/LFS verification; no remote mutation, automatic retry, adoption, rollback or resume was added.

**Local validation:** Workspace tests passed (29 Rust tests), frontend production build, all 13 browser tests, workspace Clippy and formatting. The history test covers interrupted/malformed evidence, restart, backup/restore, pagination and retaining needs-attention despite matching observations. Browser coverage includes typed read-only IPC, token clearing and lock privacy. Synthetic native CLI/desktop acceptance scripts now cover matching/drifting refs, identity/privacy refusal, unknown creation identity, GET-only provider access and lock clearing; these new integration cases have not run here because this workstation lacks a verified LUKS/EFS workspace. Native desktop compilation and Linux/Windows acceptance of this increment remain pending CI.

**Native acceptance:** Signed commit `9804940` passed [run 43417766154](https://github.com/hrishi072/repo-stealer/actions/runs/43417766154): quality/minimum Rust, Linux/Windows native CLI and real WebKitGTK/WebView2 history/reconciliation workflows, browser tests, installer/package checks, both reciprocal recovery directions and staging cleanup. GitHub verified the commit signature. These cases used synthetic providers and real LUKS/EFS, with GET-only reconciliation assertions.

**Next:** Alpha.6 remains the published installer release; no new tag/release was created. Provider API cancellation follows as a separate increment above. See [history scope and usage](docs/MIGRATION-HISTORY.md).

## 2026-11-13 — alpha.7 release requested, Actions still blocked

**Release gate:** A fresh manually dispatched [full release-check run](https://github.com/hrishi072/repo-stealer/actions/runs/43408484923) on `2bfbf92a5ac3c0bca117e4e6b1ddde340e6cc037` ended before any runner steps started. Staging and quality both received GitHub's account payment/spending-limit annotation; native Linux/Windows, desktop, interoperability and release jobs were skipped. This is an infrastructure block, not a new application test failure. No temporary staging draft was created (confirmed through the releases API), and no alpha.7 tag or release was created. Alpha.6 remains the published installer release.

**Local recheck:** Root and standalone desktop formatting, workspace Clippy, all 28 release-mode Rust tests, production UI compilation and all 12 browser tests passed. The local system Cargo has no rustup/toolchain selector, so the Rust 1.88 minimum-compiler check could not run locally; its previous native CI acceptance remains recorded below. These checks do not substitute for native EFS/LUKS, installed desktop or reciprocal recovery gates.

**Resume:** After the account billing/spending-limit problem is resolved, dispatch the full main acceptance workflow again. Require all applicable jobs including cleanup to pass, then create a signed release-preparation commit without `[skip ci]` and a signed `v0.1.0-alpha.7` tag. The tagged workflow must repeat the complete matrix before publication. Download all ten resulting packages and verify SHA256SUMS before recording publication. Billing settings were not changed; publication remains pending.

## 2026-11-13 — bounded LFS transfers accepted

**Done:** Development alpha.7 defaults to four bounded LFS workers, with `--lfs-workers 1..4` for HTTPS LFS capture and execute-new. Workers stop queued work on failure and join before staging cleanup; worker failures remain distinct from user cancellation. Serial batches, no retries, source/identity/policy checks, exact ref leases and pre-ref independent payload verification remain mandatory. Snapshot/backup formats and same-key recovery are unchanged.

**Measurements:** Three alternating serial/four-worker samples per profile were measured through real encrypted capture and offline restore on both OSes. The final controlled 100 ms/object loopback workload showed 2.9–3.9× object-phase speedups and about 24–43% lower complete capture medians. Observed requests stayed within the configured cap and each object was requested exactly once. Two-second header/body stalls completed cancellation in about 1.9–2.3 s with two in-flight payloads and no snapshot publication; blocked calls still retain the request-timeout boundary (up to 60 seconds). See [methodology and raw samples](docs/LFS-PERFORMANCE.md), not a general Internet-speed claim.

**Windows fix:** Earlier selected-default runs stopped safely with needs-attention in independent verification. Fixed-stage diagnostics identified missing EFS attributes in the audit tree; the anonymous controlled clone probe succeeded. Audit cloning now starts inside a newly initialized/probed encrypted directory. Empty LFS targets are allocated serially, request EFS at creation and are checked before payload bytes; workers only stream into prepared files. Local capture/restore share the no-replace allocator. Final tree verification remains mandatory, with fixed entry-role/failure codes and no arbitrary paths, credentials or response bodies in reports.

**Validation:** [Run 43401806969](https://github.com/hrishi072/repo-stealer/actions/runs/43401806969) passed every application test/build/package job on `702500f94a1a55a6d42e754d16a0b0c51e0a8438`: quality/minimum Rust, native Linux/Windows engine and bounded LFS benchmarks, both-provider migration/failure checks, 12 browser tests per OS, real WebKitGTK/WebView2 workflows, installed DEB/NSIS and extracted AppImage launch/version checks, RPM packaging/digests and reciprocal vault/Git/remote/LFS recovery. Local formatting/Clippy, 28 Linux root tests and 12 browser tests passed across this increment. Provider data is synthetic; no live destination writes were used. Desktop RPM distribution installation remains untested.

**CI cleanup:** GitHub refused to start the cleanup job because recent payments failed or the account spending limit needed attention (provider annotation). No billing setting was changed. After the run ended, its verified private draft `ci-staging-43401806969-1` (release ID 444042258) was deleted manually and absence confirmed. The workflow conclusion is failure solely for that cleanup job; functional jobs are green.

**Publication/next:** Signed code/test/docs commits are pushed on main as `0.1.0-alpha.7`; no alpha.7 release was requested or published. Alpha.6 remains the installer release. Next: an encrypted migration-history UI with read-only receipt/reconciliation reports, and separately promptly interruptible stalled HTTP requests. Keep existing destinations protected; automatic resume/rollback/sync writes remain separate work.

## 2026-11-12 — published LFS alpha.6

**Release:** Signed [v0.1.0-alpha.6](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.6) was published on 2026-11-12 from `a71d9cef42f35d43dee332f6526abfc36e733579`. Four desktop installers (Linux x86_64 DEB/RPM/AppImage and Windows x86_64 NSIS setup EXE), six CLI packages and SHA256SUMS are available.

**Acceptance:** The [signed-tag workflow](https://github.com/hrishi072/repo-stealer/actions/runs/43170426846) passed quality/minimum Rust, native Linux/Windows encryption and Git/LFS capture/restore/migration suites, 12 browser tests per OS, real WebKitGTK/WebView2 workflows, fresh DEB/NSIS installation and extracted AppImage launch/version checks, RPM packaging/digests, reciprocal vault/Git/remote/LFS recovery, tag/version verification, publication and temporary-draft cleanup. Provider tests use disposable synthetic TLS services and real LUKS/EFS rather than live hosting accounts. Desktop RPM installation on Fedora/openSUSE remains untested.

**Compatibility:** LFS capture is explicit via the checkbox/`--include-lfs`; restore and guarded new-private migration automatically verify archived payloads. Git manifest v3 requires alpha.6; v1/v2 snapshots and same-key backup containers remain supported. Git 2.48+ and verified LUKS/EFS storage remain required. Source commits/tag are SSH-signed; installers are not OS code-signed.

**Asset verification:** Post-publication verification on 2026-11-12 downloaded all ten package assets into ignored `dist/releases/v0.1.0-alpha.6/`; every SHA-256 matched the published SHA256SUMS. The tagged release workflow completed staging cleanup.

**Next:** Measure LFS throughput/cancellation on representative repositories before adding bounded concurrency; retain completeness, privacy, no-overwrite and independent verification gates.

## 2026-11-12 — encrypted LFS accepted

**Done:** Development alpha.6 introduces optional all-reachable-history LFS capture from standard local caches or explicit HTTPS Batch/Basic transfer, strict pointer/size/SHA-256 verification, authenticated manifest v3 with bounded streaming payloads, offline restore into the standard LFS cache, unchanged same-key backups, desktop checkbox/results and reviewed migration counts. Guarded migration refuses incomplete Git-only LFS sources before creation, uploads/download-verifies payloads before ref publication and verifies them again after independent cloning. Endpoint/action/credential isolation and incomplete-operation boundaries are documented in [GIT-LFS.md](docs/GIT-LFS.md).

**Validation:** [Run 43167395183](https://github.com/hrishi072/repo-stealer/actions/runs/43167395183) passed every applicable job on `610598521c767c9fa6182852736d4cb7cc1ca879`: formatting/Clippy/minimum Rust, native Linux/Windows encrypted Git/LFS capture and offline restore, both-provider guarded migration/failure suites, 12 browser tests per OS, real WebKitGTK/WebView2 LFS capture and recovered-snapshot migration, fresh DEB/NSIS installation and extracted AppImage launch/version checks, RPM packaging/digests, and reciprocal Linux-to-Windows/Windows-to-Linux vault/Git/remote/LFS recovery. Temporary staging cleanup passed. Tests use disposable synthetic TLS services and real LUKS/EFS; no live provider writes are used. Desktop RPM installation on Fedora/openSUSE remains untested. Local Linux also passed 23 root Rust tests, Clippy, formatting, production UI compilation and all 12 browser tests.

**Build fixes:** The first Linux GUI run exposed a tall capture dialog; its body now scrolls independently while the footer remains visible, with a short-window browser regression test. Windows correctly rejected CRLF pointers generated by Python text mode; fixtures now write canonical LF bytes and assert committed blob encoding. Strict production pointer parsing and TLS verification remain unchanged. GitHub verified all three implementation/fix commit signatures.

**Publication:** Signed implementation/test/docs commits are pushed on `main` as development `0.1.0-alpha.6`. Alpha.6 is not tagged or released by this task; the published alpha.5 installers remain unchanged. LFS manifest v3 requires alpha.6 for Git restore; existing v1/v2 and same-key backup containers remain compatible.

**Next:** Measure LFS throughput/cancellation on representative repositories, then add bounded concurrency with the same verification gates. Broader namespaces, credential types, pointer extensions, hosting metadata and explicit reconciliation remain separate increments.


## 2026-11-10 — guarded private migration accepted

**Done:** Separate encrypted, expiring new plans and exact typed confirmation for GitHub/GitLab personal repositories, cloud/self-hosted. Scope/actor/namespace proofs, full offline source verification before exclusive private creation, disabled destination automation, unique guard and atomic exact ref leases, source-default configuration/protection, independent clone/fsck/ref verification, and immutable encrypted intent/result entries. Existing destinations cannot be adopted. Review binds instance, source SHA-256 and exact refs; metadata clears on lock. See [guarded migrations](docs/GUARDED-MIGRATIONS.md) for limits and administrative-race boundaries.

**Acceptance:** [Run 42834823523](https://github.com/hrishi072/repo-stealer/actions/runs/42834823523) passed every applicable job on `5544268`: Rust formatting/Clippy/minimum compiler; full native Linux/Windows encrypted archive, preflight and guarded receive-pack suites; 10 browser tests on both OSes; real WebKit/WebView2 private creation/verification and lock privacy; fresh DEB/NSIS installation and extracted AppImage version/launch checks; RPM packaging/digests; and reciprocal archive/Git/remote recovery. Provider writes use disposable synthetic TLS fixtures, not live accounts or production repositories. Desktop RPM installation on Fedora/openSUSE remains untested.

**Safety/compatibility:** One-shot plans never retry/adopt uncertain creations or delete repositories. GitHub Free's exact private-ruleset subscription response is normalized separately from permission/rate-limit errors. The real API was queried read-only on this code repository to confirm that response. Native input replacement now uses the input prototype setter and input/change events to keep React state synchronized across both webviews; it still exercises real forms and Rust IPC. Compiler caches speed repeated/tagged checks without replacing tests.

**Release:** Signed [v0.1.0-alpha.5](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.5) was published on 2026-11-10 from `50039eb572a0b699624cbffea03ffea0d527c8b0`. The [tagged workflow](https://github.com/hrishi072/repo-stealer/actions/runs/42837727670) passed quality, native Linux/Windows engine and desktop, reciprocal recovery, release and staging-cleanup jobs. Four desktop and six CLI packages plus SHA256SUMS are available. Vault/Git snapshot/backup formats and same-key recovery are unchanged. Source commits/tag are SSH-signed; installers are not OS code-signed.

**Release verification:** Post-publication verification on 2026-11-12 downloaded all ten packages into ignored `dist/releases/v0.1.0-alpha.5/` and independently matched every SHA-256 digest in SHA256SUMS. GitHub reports the tagged source commit signature valid, and the tagged run left no temporary staging draft.

**Next:** Encrypted LFS payload capture/restore and transfer, then broader namespaces/credential types and resumable execution with explicit reconciliation. Existing-destination writes and automatic retries remain separate work.

## 2026-11-10 — destination preflight accepted

**Done:** Shared read-only migration service, CLI `migration plan` and desktop Migration plans page for GitHub.com/GitHub Enterprise Server and GitLab.com/self-hosted GitLab, including relative URL prefixes. The complete source archive is authenticated before network access. Provider identity and clone origins are bound to the selected instance/path; API identity/roles and Git refs/HEAD are rechecked. Plans flag unavailable/stale state, incomplete policies and conflicts, preserve destination-only refs, and always keep write authorization unproven. Desktop plans are session-only, paginated and cleared on lock/new preparation. No destination write operation exists. See [migration plans](docs/MIGRATION-PLANS.md).

**Acceptance:** [Run 42806187044](https://github.com/hrishi072/repo-stealer/actions/runs/42806187044) passed all applicable jobs on source commit `6cd157d`: formatting/Clippy/Rust 1.88, native Linux/Windows engine and encrypted-storage tests, both-provider synthetic TLS API/Git preflight, eight browser tests on both OSes, real WebKit/WebView2 workflows, API cancellation/recovery and populated-plan lock privacy, reciprocal vault/Git/remote recovery, CLI packages and fresh desktop installers. Installed DEB/NSIS and extracted AppImage startup verify the backend version. Desktop RPM packaging/identity/digest checks passed; Fedora/openSUSE desktop RPM installation remains untested. No live hosting account or production repository was used by provider tests.

**Build fixes:** The disposable PKI uses a separate CA/server leaf and signed CRL, satisfying Rustls and Windows Schannel without relaxing production TLS/revocation policy. Generated bundle outputs are cleaned before bundling so cached older installers cannot be relabeled. Compiled dependency caches remain reusable. Temporary CI draft cleanup passed.

**Publication:** Development version is `0.1.0-alpha.5`; signed implementation/test/docs commits are pushed to `main`. No alpha.5 release tag was published in this task. Latest published installers remain [alpha.4](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.4). Vault/backup formats and same-key recovery are unchanged.

**Next:** Explicit guarded destination creation/push, with fresh write-scope/policy checks, independently verified object graphs/ancestry, ref leases, encrypted recovery evidence and execution reports. SSH/proxies, external LFS/submodule payloads, hosting metadata and resumable/bulk work remain separate increments.

## 2026-11-10 — published HTTPS capture alpha

**Done:** Explicit HTTPS capture through CLI/UI with transient username/token credentials, custom CA trust, isolated network/offline workers, pre/post source observations, manifest v2 provenance and bounded default-HEAD LFS/gitlink reporting. Redirects/alternates/bundle URIs and recursive external fetches are refused. Report metadata clears on lock. Linux uses a new private tmpfs browser profile; Windows retains incognito WebView2. Unix Git session/restored root permissions are explicitly private.

**Acceptance:** [Run 42791025283](https://github.com/hrishi072/repo-stealer/actions/runs/42791025283) passed all jobs: native engine and desktop flows on both OSes, source-change/trust/auth failure cases, reciprocal remote Git/backup recovery, UI cancellation/privacy, Linux profile policy tests and existing packaging/launch gates. No real hosting credentials or production repositories used. See docs/REMOTE-CAPTURE.md and docs/TESTING.md for precise limits and evidence.

**Release:** Published signed [v0.1.0-alpha.4](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.4) from `fe15b63` after the [tagged workflow](https://github.com/hrishi072/repo-stealer/actions/runs/42792675341) passed every gate and staging cleanup. Four UI and six CLI assets plus SHA256SUMS are available. All ten downloaded package hashes matched; local copies are in ignored `dist/releases/v0.1.0-alpha.4/`. Manifest v2 needs alpha.4 for Git restore; vault/backup identity and container format are unchanged. Source commits/tags are SSH-signed, application packages are not OS code-signed.

**Next:** Implement destination preflight/read-only plans before destination writes. SSH/proxies, API metadata, actual LFS/submodule payload transfer, automatic wiki discovery and resumable/bulk jobs remain future work. Preserve encryption and no-overwrite gates.

## 2026-11-10 — HTTPS capture implementation

**Implemented:** HTTPS-only acquisition through native Git, separate network/offline workers, private username/token authentication and optional PEM CA trust, advertised ref/HEAD comparisons before acquisition and after independent verification, remote manifest v2 provenance and bounded default-HEAD LFS/gitlink reporting. Added CLI capture-remote with secret stdin JSON, UI source/auth/CA fields, report rendering and remote cancellation. Tokens remain outside URLs/argv/env/archives/activity and use only an ephemeral store in verified encrypted working storage.

**Local validation:** Formatting/Clippy and production UI compilation passed, Rust policy tests passed, and all six browser tests passed. Synthetic HTTPS server infrastructure works. Native LUKS/EFS remote acceptance and cross-OS remote snapshot recovery are pending CI; do not claim them or an alpha.4 release yet.

**Next:** Resolve actual native acceptance failures, review persisted provenance/security boundaries, update docs with evidence, push signed commits and publish alpha.4 only after the full matrix passes. Current published UI release remains alpha.3. No real hosting credentials or production repositories used.

## 2026-11-09 — published desktop alpha

**Done:** Fixed native driver readiness/diagnostics, PowerShell edition mismatch, DOM refresh retries and Selenium’s mistaken backup-file upload. The real UI completes vault, verified LUKS/EFS workspace, full-history capture/restore and same-key backup/verify/recovery on both OSes. Produced desktop DEB/RPM/AppImage and Windows NSIS, with distinct package identity and prerelease-safe RPM version mapping. Native compiled dependencies are cached without retaining installer output.

**Validation:** Complete successful run: https://github.com/hrishi072/repo-stealer/actions/runs/42626327189 . Quality, root/native/browser tests, both reciprocal recovery directions, desktop workflows, DEB/AppImage/NSIS launch checks and RPM metadata/digests passed. Windows NSIS uninstall also passed. Installer source tests use synthetic data and real encryption checks; no production repository or credentials were used.

**Release:** Published signed [v0.1.0-alpha.3](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.3) from `10b066f`. The [tagged workflow](https://github.com/hrishi072/repo-stealer/actions/runs/42627291642) passed all acceptance, signature/version, publication and cleanup jobs. Four UI installers, six CLI assets and SHA256SUMS are available. All four downloaded UI assets matched their published SHA-256 digests; local copies are in ignored `dist/releases/v0.1.0-alpha.3/`. Commits/tag use the existing personal SSH signing key; application packages are not OS code-signed.

**Next:** Return to remote acquisition/provider capabilities. Desktop RPM installation on Fedora/openSUSE, OS package signing, ARM64, hosting connections and resumable jobs remain future work. Preserve all existing encryption and no-overwrite gates.

## 2026-11-08 — desktop UI in progress

**Done locally:** Tauri/React desktop foundation connected to a shared Rust application service. Vault create/unlock/lock, verified workspace setup, local capture/Git restore and same-key backup/verify/restore have typed commands. Background jobs expose actual phase progress; keys stay in Rust. Paginated catalog, safe text rendering, keyboard-accessible modals and an explicit browser-preview boundary are implemented.

**Validation:** 18 root Linux unit tests, Clippy and production frontend build passed; five headless browser tests passed. Native shell/installer and real WebKitGTK/WebView2 workflow tests are being added to CI and are not yet observed passing. Developer machine lacks WebKitGTK build dependencies. No alpha.3 release claimed. See docs/DESKTOP.md.

**Next:** Resolve native CI, retain EFS/LUKS enforcement, then continue secure remote acquisition and external-content fidelity. Remote UI connections remain unavailable until backed by a tested transport. Sign and push commits; publish only after the full acceptance matrix passes.

## 2026-11-08 — encrypted Git working storage and local snapshots

**Done:** Added verified workspaces (Linux ext4/XFS on LUKS, Windows EFS), local full-history Git capture/restore, independent bundle/object verification, exact refs/symbolic refs/HEAD, reftable output and no-replace publication. Git environment/temp/config/hooks are isolated. Added cancellation/timeouts, source-change checks and native encrypted-filesystem/cross-OS tests. Git 2.48+ required; no source/provider credentials or production repositories touched.

**Validation:** Local formatting/Clippy/release build and 17 unit tests passed. Native CI passed on Ubuntu 22.04 with a real ext4/LUKS image and Windows Server 2022 with EFS; all Git history/ref/HEAD/SHA-256/empty/detached, mutation, rejection and crash tests passed. Both reciprocal Git snapshot restore jobs passed. Linux raw-image scans found no plaintext marker, Windows checked EFS on crash remnants, and native DEB/RPM/AppImage/EXE/ZIP packages passed existing checks. Verified run: https://github.com/hrishi072/repo-stealer/actions/runs/42488129629 . Readonly-pack flushing and Windows Git environment-path issues found in the first run were fixed without weakening encryption checks. Release and signed-tag validation also passed: https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.2 ; https://github.com/hrishi072/repo-stealer/actions/runs/42488695094 .

**Risks:** Linux initially accepts only ext4/XFS LUKS; Windows requires EFS (not BitLocker-only/Home editions without EFS). OS filesystem keys are separate from portable vault keys. External LFS payloads, submodule repositories, worktree files, reflogs/unreachable history and hosting metadata are outside snapshot scope. Source must be quiescent; captured snapshots are full, not incremental/resumable Git transfers. EFS leaves some filesystem metadata visible; reftable keeps branch names in encrypted files.

**Next:** Add remote acquisition/LFS/wiki/provider capabilities without weakening workspace verification. Signed alpha.2 is published and all release gates passed.

Read first: docs/GIT-SNAPSHOTS.md, docs/SECURITY.md, docs/DECISIONS.md. Preserve signed tags, source repositories and existing destination paths.


## 2026-11-08 — encrypted storage and release increment

**Done:** Implemented age-encrypted immutable objects and bounded encrypted catalog, exclusive locking, same-identity portable backup/verify/restore, explicit plaintext export, typed passphrase input and a committed synthetic compatibility fixture. Added Linux/Windows native CI, reciprocal fixture restores, CLI packaging and tag-triggered prereleases. Created private GitHub repo hrishi072/repo-stealer and local personal SSH signing configuration following Clash of Bots.

**Validation:** Local Linux: 11 unit tests passed, formatting/Clippy and native build passed. CLI roundtrip, corruption, no-clobber, plaintext marker scans and killed-writer recovery passed. First remote run passed Linux storage/CLI tests and Rust 1.88 checks. It exposed Python 3.10 packaging incompatibility and a Windows-only test attempting to read the mandatory-locked empty coordination file. Final tagged workflow passed quality, native Ubuntu/Windows tests and CLI crash checks, DEB/RPM/AppImage and EXE/ZIP packaging, reciprocal Linux/Windows fixture restores, SSH release-tag verification, publication and staging cleanup. Release: https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.1 ; verified run: https://github.com/hrishi072/repo-stealer/actions/runs/42484519465 . Actions artifact quota was exhausted; temporary draft-release transport resolved it without deleting other project data or changing billing.

**Risk:** Experimental application format, no independent application crypto review. Age scrypt policy is fixed at N=65536, not adaptive. Windows inherits parent ACLs and lacks Unix directory fsync guarantees. No password rotation, recovery-code UI, indexed DB, Git transport, encrypted Git working volume, Tauri UI or MSI. Backups include all deliberately imported objects, with no field-aware secret filtering.

**Next:** Implement verified encrypted Git working storage and local Git capture/restore before provider APIs. Storage/backup alpha is published; all implemented behavior and requested native package outputs passed the tagged release run.

**Do not touch:** Never run legacy migration scripts against user data, disable TLS/SSH verification, expose passphrases in argv/env, overwrite existing backup/restore destinations, or describe CLI assets as desktop UI installers. Personal private signing key must stay outside the repository/CI.

Read first: README.md, docs/SECURITY.md, docs/DECISIONS.md and docs/RELEASING.md.


## 2026-11-08 — Codex / GPT-6 family

**Done:** Inspected legacy Python scripts without running or changing them; read supplied guide as reference; ran REA readiness diagnostic; created architecture, security, product, roadmap, decision and audit records. Implemented read-only Rust heads/tags comparison with a CLI and synthetic examples.

**Validation:** `cargo test --workspace --offline`: 4 passed, 0 failed. `cargo fmt --all -- --check` and Clippy with `-D warnings`: passed. Linux release executable built and sample comparison produced preserve/ancestry-check/create-candidate/unchanged results. Malformed snapshot exited 1. Local documentation links verified. Built with rustc/cargo 1.99.0 on openSUSE; Windows build and declared minimum Rust version are not tested.

**Broken or risky:** No encryption, backup, provider adapter, transfer engine, desktop UI or installers yet. REA MCP is absent and readiness reports missing registration; source audit is not REA execution evidence. Encryption of active Git scratch storage remains the highest design risk.

**Next:** Prove cross-platform encrypted working storage, database and blob recovery; build minimal native packaging spike; then offline backup round-trip and local Git fixture transfer. See docs/ROADMAP.md for acceptance criteria.

**Do not touch:** Do not run the legacy pull/push scripts against user data, disable SSH/TLS verification, or interpret a source deletion as permission to delete destination work. Keep secrets out of code, logs and test fixtures. Proposed capabilities must not be presented as implemented.

Read first: README.md, docs/ARCHITECTURE.md, docs/SECURITY.md, docs/DECISIONS.md. Update this record with actual evidence when the implementation changes.
