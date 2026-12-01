# Verification, failure behavior and rollback

Alpha.6 adds [encrypted LFS payload capture, offline restore and guarded migration](GIT-LFS.md). Capture remains Git-only unless explicitly enabled. LFS manifest v3 requires alpha.6; older snapshot and same-key backup formats remain readable.

## Current prototype

```sh
cargo fmt --all -- --check
cargo test --workspace --offline
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo build --release --offline -p repo-stealer-cli
./target/release/repo-stealer plan examples/source.refs examples/destination.refs
```

Expected: all tests pass; output preserves `destination-work`, marks `main` as changed requiring ancestry checks, proposes `new-feature` as a candidate, and leaves tag `v1` unchanged. Invalid snapshots exit nonzero. These fixtures are synthetic, not real repository data.

Observed 2026-11-08 on openSUSE, Rust/Cargo 1.99.0: 4 core tests passed, 0 failed; formatting and Clippy passed; release build succeeded; example CLI output matched the expected four classifications; malformed-input subprocess returned exit 1. Local documentation links resolved. No real Git transport, hosting API, encryption, Windows build or installer was tested. The manifest's Rust 1.85 minimum still needs CI verification.

## Encrypted storage increment

```sh
cargo test --workspace --release --locked -- --test-threads=1
cargo build --release --locked -p repo-stealer-cli
python3 scripts/test_cli.py target/release/repo-stealer
python3 scripts/test_cli.py target/release/repo-stealer --restore-fixture tests/fixtures/portable-v1.rsbackup
```

Use `target/release/repo-stealer.exe` on Windows. Release-mode tests keep the real scrypt policy fast enough for CI; no test-only weaker password policy is compiled. Storage tests cover multi-chunk/empty objects, same-identity standalone recovery, wrong passwords, truncation, tampering, trailing bytes, excessive lengths, traversal, duplicate paths, object substitution, failed inputs, exclusive locks and Unix permissions/symlinks. CLI tests additionally kill an active writer and scan the remaining vault for plaintext markers before verifying/reopening it. The native matrix exchanges new fixtures in both directions.

Local Linux observation on 2026-11-08: 4 planner + 7 storage tests passed; CLI roundtrip/corruption/no-clobber/plaintext scan/killed-writer recovery passed; formatting and Clippy passed. Tagged CI passed on native Ubuntu 22.04 and Windows Server 2022: 11 Linux unit tests and 10 Windows unit tests (Unix permission/symlink case is platform-specific), CLI crash recovery, committed fixture restore, reciprocal OS-produced backup restores, DEB installation on Ubuntu, RPM installation on Fedora 43/openSUSE Leap 16.0 and AppImage launch. Release run: https://github.com/hrishi072/repo-stealer/actions/runs/42484519465 . A transitive proc-macro-error2 dependency currently emits a future-incompatibility warning on Rust 1.99; it does not fail these checks and requires tracking when upgrading dependencies.

## Remaining migration release checks

- Local Git fixture with merge history, annotated/signed tags, notes, empty repository, SHA-256 compatibility handling, LFS and wiki; compare actual object IDs and ref manifests after round-trip.
- Changed destination between preview/apply; protected ref rejection; mismatched identities; hidden/unavailable refs and source changes during capture. No partial success disguised as complete.
- API paging, expired tokens, rate limiting, transient failures and a timeout after successful remote create. Retry must reconcile without duplicate issues/comments.
- Vault/backups: wrong key, altered chunks/header, truncation/trailing data, unknown versions, path traversal, oversized KDF/records, disk full and interrupted publication; password change and recovery on another machine. Verify no plaintext markers in scratch, journal, WAL, logs or crash leftovers.
- Manual user path: unlock -> connect disposable source/destination -> preview -> migrate -> inspect history and issue mappings -> export encrypted backup -> restore offline on a second machine -> inspect verification report.
- Native package installation, launch, uninstall and data preservation on the documented Linux/Windows matrix; signatures, assets and runtime dependencies checked. Performance benchmark with/without encryption and against legacy script baseline.

## Failure map

| Failure | Required behavior |
| --- | --- |
| Source unavailable or rate limited | Pause/retry bounded reads; retain last verified checkpoint and explain wait. |
| Destination write uncertain | Stop dependent writes and reconcile remote state. |
| Disk full / crypto authentication error | Do not publish incomplete snapshot or replace a valid backup. |
| Process crash / machine restart | Recover durable job state; decrypt only after unlock; reconcile in-flight steps. |
| Changed destination / divergence | Stop automatic writes and regenerate plan. |
| Unsupported metadata | Archive if accessible and report archive-only/unsupported, not silent omission. |
| Lost key | Recovery key/envelope only; no bypass or remote password reset. |
| Incompatible backup/schema | Reject with version guidance; preserve original for compatible reader. |

## Rollback

Current prototype makes no repository or application data changes; deleting its build output is sufficient to remove the executable. The workspace has no usable Git history at initialization, so no last-good commit is claimed.

Future local schema migrations require a verified encrypted snapshot and compatibility plan before mutation; restore into a new vault rather than overwriting the only copy. Keep old backup readers or migration tooling for historical formats.

Remote operations cannot be rolled back as one transaction. Record created resource IDs and prior ref values; pause on partial failures. Restoring remote refs requires a fresh review and leases so intervening user work is preserved. Do not auto-delete recreated issues/PRs to simulate rollback. A migration remains a copy until a separate user-authorized source decommissioning step.

## Encrypted Git increment

Local checks: `cargo test --workspace --release --locked -- --test-threads=1` (17 tests), formatting, Clippy and release compilation. Pure policy tests do not claim a real encrypted end-to-end run on an unsupported developer filesystem.

The native matrix runs `python scripts/test_git.py <native-binary> --fixture-out fixture/git-portable.rsbackup` on a verified LUKS ext4 mount (Linux) or newly initialized EFS directory (Windows), then exchanges these Git-containing backups in the interoperability jobs. No encryption-check bypass exists. `ci_workspace.py` is restricted to Linux GitHub runners and exclusively creates/formats a disposable regular-file image. A retained uncompressed marker provides a positive raw-storage encryption check after unmount.

Coverage: refs/symbolic refs/HEAD and complete reachable object-ID inventory; merge history, annotated/lightweight tags, notes/remotes, detached/unborn HEAD, empty and SHA-256 repositories; existing/unencrypted destination rejection; shallow/promisor rejection; source ref changes during capture; kill during vault encryption after Git finishes; ciphertext marker scans and Windows EFS inheritance on crash remnants. An immutable read-only pack regression verifies platform-specific synchronization preserves protection.

Initial Linux native capture passed but restore exposed reopening read-only Git packs for writing. The fix uses read-only fsync handles on Unix and temporarily clears/restores the read-only attribute around Windows FlushFileBuffers. Windows EFS initialization passed; the initial Git invocation failure triggered normalization of Windows Git environment paths and phase-specific errors. Final native run passed on Linux (17 unit tests) and Windows (15 unit tests, excluding Unix-only cases), including both full Git integration suites and reciprocal cross-OS Git restores: https://github.com/hrishi072/repo-stealer/actions/runs/42488129629 .

Alpha.2 release acceptance repeated the complete matrix successfully, including signed-tag verification and package publication: https://github.com/hrishi072/repo-stealer/actions/runs/42488695094 .

## Desktop increment

`npm --prefix apps/desktop ci && npm --prefix apps/desktop run build` checks the production renderer. `npm --prefix apps/desktop test` runs five Playwright browser tests covering honest preview gating, typed IPC requests, passphrase clearing, focus preservation while polling, untrusted names rendered as text, locking and minimum-width keyboard/modal navigation. Mocked IPC is limited to browser tests and is not native execution evidence.

The new desktop CI matrix builds native installers, then uses tauri-driver + Selenium to drive the real WebKitGTK/WebView2 window through create vault -> verified encrypted workspace -> capture synthetic full history -> Git restore/object equality -> same-key backup -> lock -> standalone vault recovery. Linux uses the existing disposable LUKS image and raw-image scan, Windows EFS. Native results are pending the first run.

The first native desktop run compiled the Linux application and produced a DEB, but Tauri’s RPM bundler rejected `0.1.0-alpha.3` as an RPM Version. Packaging now builds a separate RPM with Version `0.1.0` / Release `0.alpha.3`, and native UI testing runs before installer bundling. Windows and subsequent native workflow results are still pending.

Windows also compiled the desktop executable and NSIS installer. Its first WebDriver session failed before application interactions because Edge driver 156 did not match the installed WebView2 runtime 131. CI now selects a matching driver from Microsoft’s endpoint and checks its Authenticode signer before use. This does not alter the application’s installed runtime.

### 2026-11-09: native driver startup fixes

Run 42495767143 passed quality, both native CLI suites and both reciprocal recovery jobs. Desktop native compilation passed on both OSes, but UI automation did not start: Linux lost its initial WebDriver connection; Windows launched legacy PowerShell with PowerShell 7 module paths and could not load the Authenticode command. The harness now waits for both native/intermediary HTTP status endpoints and inherits driver diagnostics. Signature verification uses the runner’s PowerShell edition and still requires a valid Microsoft signer. Successful native compilation is cached even if a subsequent test fails. Installer publication remains gated on the complete matrix.

Installer acceptance additionally installs the desktop DEB and Windows NSIS package and opens the installed executable through native WebDriver/IPC. Linux also launches the extracted AppImage’s AppRun without requiring FUSE in CI; the RPM’s identity and payload digest are checked. These package checks are separate from full-history/vault workflow tests on the source build. They are pending the next complete run.

With driver readiness fixed, run 42624466794 reached real Linux vault creation/unlock, LUKS workspace verification and repository capture. Its next navigation hit a Selenium stale-element exception as the asynchronous archive table refreshed. Button lookup/click now retries only transient DOM interaction errors, and Xvfb starts before the D-Bus session so portal services inherit DISPLAY. Encryption validation and operation assertions are unchanged.

The same run reached Windows EFS workspace setup, full-history capture/restore with object equality, and backup creation. Entering the existing backup path triggered Selenium Remote’s automatic file-upload detection, which the local Edge driver does not implement. The harness now uses UselessFileDetector so local path fields receive literal text. No application storage or verification policy changed.

### Desktop acceptance passed

[Run 42626327189](https://github.com/hrishi072/repo-stealer/actions/runs/42626327189) passed all jobs on 2026-11-09: quality/formatting/Clippy/Rust 1.88 core checks; 18 Linux and 16 Windows Rust tests; five browser tests on each OS; real native UI vault create/unlock/lock, LUKS/EFS workspace, capture, exact Git object/ref restore, encrypted backup, verification and standalone vault recovery. Both CLI integration/crash suites and reciprocal cross-OS backup/Git recovery passed again.

Linux produced DEB/RPM/AppImage, installed and opened the DEB, and opened extracted AppImage AppRun with real IPC. Windows produced NSIS, silently installed it, opened its installed executable with real IPC, then uninstalled it. RPM identity and digest checks passed; the desktop RPM has not been installation-tested in Fedora/openSUSE (the separate CLI RPM has). Linux raw LUKS marker scans and Windows EFS inheritance checks remained enabled. No encryption bypass, fake native operations or reduced KDF policy was introduced.

The [alpha.3 signed-tag run](https://github.com/hrishi072/repo-stealer/actions/runs/42627291642) repeated the complete matrix successfully and published four UI packages, six CLI packages and SHA256SUMS. Signature/version verification and temporary-draft cleanup passed.

Post-publication verification downloaded all four UI installers and SHA256SUMS into ignored `dist/releases/v0.1.0-alpha.3/`; every UI asset matched its published SHA-256 digest.

## 2026-11-10 HTTPS acquisition increment

Local Rust formatting/Clippy, the existing release-mode suites plus two HTTPS policy tests, six browser UI tests and production frontend compilation passed. The synthetic TLS Git HTTP-backend fixture was independently exercised using Git ls-remote. Unit tests use only synthetic credentials and exercise Git’s actual credential helper parser with space/apostrophe paths and cross-repository refusal.

Real encrypted remote capture/restore, CA/auth failures, redirect/alternate refusal, mutation, timeout, reciprocal remote snapshot recovery and desktop remote capture/cancellation are wired into native CI. These Linux/Windows acceptance results have not yet been observed. See REMOTE-CAPTURE.md.

Initial alpha.4 CI (42765385067) passed native HTTPS engine acceptance on Linux and Windows. The Linux desktop also completed private HTTPS capture with a custom CA and correct inventory, then its test could not find Activity because the visible label included its job-count badge. Navigation now has stable accessible labels/current-page state and the harness uses those labels. Additional privacy changes clear decrypted remote reports on vault lock and use incognito native webviews. Final native acceptance remains pending.

Run 42766343436 passed Windows private HTTPS UI/report/cancellation, report clearing on lock, backup/recovery and installer checks, plus both native engine suites and both reciprocal remote recovery jobs. Linux failed before interaction because Wry’s incognito context was not automation-enabled. Linux now uses a fresh private tmpfs profile with no disk fallback; two tests of the actual profile module passed locally (private mode/normal-drop cleanup and rejection of non-tmpfs storage). Native CI will compile and run these policy tests plus the full GUI flow. Explicit Unix `0700` permissions were also added for Git staging and restored roots, with native remnant/destination checks. Final acceptance remains pending.

## HTTPS native acceptance passed

[Run 42791025283](https://github.com/hrishi072/repo-stealer/actions/runs/42791025283) passed the complete matrix on 2026-11-10: quality/formatting/Clippy and core Rust 1.88 checks; 20 Linux/18 Windows root Rust tests; six browser tests per OS; two Linux native browser-profile policy tests; native HTTPS auth/custom-CA/full-history/inventory/no-overwrite/source-change/redirect/alternate/timeout checks; both reciprocal remote snapshot recovery jobs; real desktop HTTPS capture, report display, cancellation during an active request, report clearing on lock and same-key backup/recovery. Existing CLI/Git/crash tests and DEB/AppImage/NSIS launch checks also passed. Desktop RPM packaging/identity/digest checks passed; Fedora/openSUSE desktop RPM installation remains untested.

The Linux policy uses the production tmpfs profile function, not an automation-only configuration. Browser profiles, Git staging and newly restored Unix roots have explicit owner-only directory permissions.

## Published alpha.4 evidence

[Tagged run 42792675341](https://github.com/hrishi072/repo-stealer/actions/runs/42792675341) repeated the complete matrix successfully, verified the SSH-signed version tag, published four desktop plus six CLI assets and SHA256SUMS, and removed its temporary staging draft. The immutable tag resolves to `fe15b634700dfc2087c73f20481832515e58489f`.

All ten packages were downloaded into ignored `dist/releases/v0.1.0-alpha.4/` and independently matched the published SHA-256 digests. A transient CDN download failure was retried without changing the published assets.

## Alpha.5 destination plans

`python scripts/test_migration.py PATH_TO_CLI` runs synthetic GitHub/GitLab API and Git HTTP fixtures on real verified LUKS/EFS (`RS_ENCRYPTED_PARENT` on Linux), including failures, source authentication, stale observations and no-write assertions. Native CLI CI runs it before encrypted-image cleanup. Native desktop acceptance also prepares plans for both providers and checks credential/lock privacy. Browser tests cover page submission/pagination without needing a local native shell. Full acceptance results are recorded in HANDOVER.md; live provider accounts are not used by tests.

Read-only planning increment acceptance: [run 42806187044](https://github.com/hrishi072/repo-stealer/actions/runs/42806187044) passed all applicable jobs, including native CLI and desktop on both OSes, eight browser tests per OS, both reciprocal recovery directions, installed version verification and private-draft cleanup. The release job was intentionally skipped for that main-branch build; guarded-write and publication evidence follows below.

## Guarded private creation

`python scripts/test_new_migration.py CLI` uses synthetic personal-provider TLS APIs and real smart-HTTP receive-pack on verified LUKS/EFS. Native desktop acceptance also creates and verifies two private fixture repositories through real IPC. Existing archive/read-only checks and reciprocal recovery remain enabled. Acceptance and publication results are recorded below.

Guarded new-private migration acceptance passed in [run 42834823523](https://github.com/hrishi072/repo-stealer/actions/runs/42834823523) on Linux and Windows, including both native UI creation flows, exact review/confirmation, failure/race/no-retry cases, encrypted receipt recovery, all existing reciprocal recovery and fresh installer/version checks. See [guarded migration scope](GUARDED-MIGRATIONS.md). The [alpha.5 signed-tag workflow](https://github.com/hrishi072/repo-stealer/actions/runs/42837727670) repeated these gates successfully, verified the signed tag, published packages and removed its temporary staging draft.

Post-publication verification on 2026-11-12 downloaded all ten packages into ignored `dist/releases/v0.1.0-alpha.5/` and independently matched every SHA-256 digest in SHA256SUMS. GitHub reports the tagged source commit signature valid, and the tagged run left no temporary staging draft.

## Encrypted LFS acceptance

[Run 43167395183](https://github.com/hrishi072/repo-stealer/actions/runs/43167395183) passed every applicable job on `610598521c767c9fa6182852736d4cb7cc1ca879`: formatting/Clippy/minimum Rust, native Linux/Windows encrypted Git/LFS capture and offline restore, both-provider guarded migration/failure suites, 12 browser tests per OS, real WebKitGTK/WebView2 LFS capture and recovered-snapshot migration, fresh DEB/NSIS installation and extracted AppImage launch/version checks, RPM packaging/digests, and reciprocal Linux-to-Windows/Windows-to-Linux vault/Git/remote/LFS recovery. Temporary staging cleanup passed. Tests use disposable synthetic TLS services and real LUKS/EFS; no live provider writes are used. Desktop RPM installation on Fedora/openSUSE remains untested.

Windows fixtures write binary LF pointer bytes and assert the committed encoding; production validation still refuses noncanonical pointers. The capture dialog keeps its footer visible while its body scrolls, verified at a 900×620 browser viewport and through both native webviews. The main acceptance run preceded the signed-tag publication below.

## Alpha.6 release acceptance

The [signed-tag workflow](https://github.com/hrishi072/repo-stealer/actions/runs/43170426846) passed quality/minimum Rust, native Linux/Windows encryption and Git/LFS capture/restore/migration suites, 12 browser tests per OS, real WebKitGTK/WebView2 workflows, fresh DEB/NSIS installation and extracted AppImage launch/version checks, RPM packaging/digests, reciprocal vault/Git/remote/LFS recovery, tag/version verification, publication and temporary-draft cleanup.

Published [v0.1.0-alpha.6](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.6) from immutable signed tag source `a71d9cef42f35d43dee332f6526abfc36e733579`. Four desktop plus six CLI assets and SHA256SUMS are available; package signing and desktop RPM distro installation remain outside the tested scope.

Post-publication verification on 2026-11-12 downloaded all ten package assets into ignored `dist/releases/v0.1.0-alpha.6/`; every SHA-256 matched the published SHA256SUMS. The tagged release workflow completed staging cleanup.

## Bounded LFS measurement development

Native jobs run `scripts/benchmark_lfs.py` on verified LUKS/EFS and emit count/timing-only JSON plus job summaries for 1/4-worker capture/restore comparisons. Native desktop tests measure cancellation at delayed LFS headers/body with no publication. Parallel migration checks upload rejection, joined workers and no Git ref publication. Comparison run 43176013068 passed both OSes and reciprocal recovery; the selected four-worker default and EFS preparation were subsequently accepted in run 43401806969. Raw samples and interpretation are in [performance methodology](LFS-PERFORMANCE.md).

## Bounded LFS selected-default acceptance

[Run 43401806969](https://github.com/hrishi072/repo-stealer/actions/runs/43401806969) passed every application test/build/package job on `702500f94a1a55a6d42e754d16a0b0c51e0a8438`: quality/minimum Rust, native Linux/Windows engine and bounded LFS benchmarks, both-provider migration/failure checks, 12 browser tests per OS, real WebKitGTK/WebView2 workflows, installed DEB/NSIS and extracted AppImage launch/version checks, RPM packaging/digests and reciprocal vault/Git/remote/LFS recovery.

New assertions cover no-replace/private payload allocation, first-error queue stop and joined workers, exact single requests per object, bounded safe failure codes, EFS-before-payload checks and no mutation retry. Raw timings and scoped cancellation are recorded in [LFS performance](LFS-PERFORMANCE.md).

GitHub refused to start the cleanup job because recent payments failed or the account spending limit needed attention (provider annotation). No billing setting was changed. After the run ended, its verified private draft `ci-staging-43401806969-1` (release ID 444042258) was deleted manually and absence confirmed. The workflow conclusion is failure solely for that cleanup job; functional jobs are green.

### Alpha.7 release retry (2026-11-13)

[Run 43408484923](https://github.com/hrishi072/repo-stealer/actions/runs/43408484923) was dispatched for the full release checks on `2bfbf92`. GitHub refused to start staging and quality because of the account payment/spending limit; all dependent acceptance jobs were skipped. No native test was executed in this retry. The staging draft was never created.

Local rechecks passed both Rust formatting scopes, workspace Clippy, 28 release-mode Rust tests, production UI compilation and 12 browser tests. The local system Cargo cannot select Rust 1.88 and rustup is unavailable, so that check remains dependent on CI. Full native Linux/Windows checks, installer/version checks and reciprocal recovery must be rerun after Actions is unblocked; earlier functional acceptance is not a substitute for the tagged release matrix.

## Guided protected storage and JetBrains Mono acceptance (2026-11-14)

[Run 43590838661](https://github.com/hrishi072/repo-stealer/actions/runs/43590838661) passed on `2d020e147d95e3cd43ff6a6733e1d2b52b364548`. Linux uses the actual UDisks2 service against an exclusively created temporary image: LUKS2/ext4 creation, verified workspace inheritance, busy-unmount refusal, raw-image plaintext absence, wrong-password rejection, successful reopen with preserved data, and refusal to reformat an existing image. The root-only harness changes no Polkit rules and provides no encryption bypass. Native Windows GUI tests create the default EFS folder with one click and then capture, restore and migrate through it. Both platforms pass 21 browser tests, including typed setup IPC, confirmation/password clearing, advanced-folder access, bundled JetBrains Mono and short-window layout. Quality/minimum compiler, native Git/LFS/provider suites, installer checks, reciprocal OS-produced backup recovery and staging cleanup all passed.

Local release Rust tests (37 passed, one privileged integration test separately exercised), Clippy, formatting, production UI build, 21 browser tests and native desktop compilation passed. The Linux disk-service roundtrip also passed locally. Retained installers match their GitHub asset SHA-256 digests; local openSUSE RPM reinstall and `rpm -V` passed. The running previous app was preserved; reopen it to load this build.

### SSH release diagnostics (2026-11-19)

The previous SSH run passed Linux but failed Windows capture and desktop discovery. SSH command failures now expose only fixed allowlisted hints (permissions, host verification, configuration, public-key authentication, missing files, name resolution, connection refusal or key format); arbitrary OpenSSH diagnostics remain inside encrypted staging and are never echoed. A unit regression checks that secret/path/banner text cannot enter these hints. Native desktop acceptance fails with the controlled fixture's public discovery result instead of an unexplained fingerprint timeout. Full native acceptance remains required before alpha.7 publication.

SSH fixture debugging additionally observes only transient `.tmp*` Git output files inside its newly created disposable synthetic session, and prints bounded text on fixture failure. It excludes the staged identity, configuration and known-host files; no real account/key/workspace is used. This replaces the misleading direct-client probe, whose separately copied key did not have the application's protected Windows ACL. Windows staged keys now explicitly request EFS at creation and verify the empty encrypted file before writing any key bytes.

Native Windows OpenSSH initializes `ProgramData` before entering its command main ([upstream startup code](https://github.com/PowerShell/openssh-portable/blob/latestw_all/contrib/win32/win32compat/w32fd.c)). The previous sanitized environments omitted it, producing an early silent exit for both Git's SSH child and public key discovery. Both now share one explicit runtime allowlist, retaining `ProgramData` while still removing Git/SSH configuration, prompts and credentials. A regression checks the allowlist and Windows runtime value. Native acceptance passed in [run 44466633504](https://github.com/hrishi072/repo-stealer/actions/runs/44466633504) on signed `d494ba2`.

### Complete alpha.7 acceptance (2026-11-19)

[Run 44466633504](https://github.com/hrishi072/repo-stealer/actions/runs/44466633504) passed all applicable jobs on `d494ba263319360e54fdc5769399cdf9b27c50c6`: minimum Rust/formatting/Clippy, native Linux/Windows CLI and encrypted Git/SSH/HTTPS/LFS capture/restore, strict wrong-host-before-auth refusal, key authentication, source-change/no-overwrite/timeout cleanup, provider and history/reconciliation suites, 23 browser tests per OS and real WebKitGTK/WebView2 SSH discovery/capture/cancel/restore. Native setup and fresh DEB/NSIS installation, extracted AppImage launch/version checks, RPM packaging/digests and both directions of vault/Git/HTTPS/LFS backup recovery passed. Staging cleanup passed. SSH fixtures use generated keys and loopback servers; no real hosting account/key was used. Desktop RPM installation on Fedora/openSUSE and native Windows agent authentication remain outside this matrix; Windows native SSH acceptance uses an explicit key file, while Linux also exercises an isolated agent.

### Alpha.7 signed-tag release verification

[Run 44468237276](https://github.com/hrishi072/repo-stealer/actions/runs/44468237276) repeated the complete acceptance matrix above on signed tag source `aa8ac055b6d9c53b0cc8305c5331760fa977bee5` and passed all jobs, including release signature/version checks, publication and staging cleanup. Post-publication verification downloaded all four desktop and six CLI packages and independently matched every SHA-256 in the published SHA256SUMS. Native Windows agent authentication and Fedora/openSUSE desktop RPM installation remain outside this acceptance scope.

## Native Windows SSH agent follow-up (unreleased)

`ssh_agent_fixture.py` uses the native Windows OpenSSH agent service only when `GITHUB_ACTIONS=true`, `RUNNER_OS=Windows` and `RUNNER_ENVIRONMENT=github-hosted`. It records service status/startup type, temporarily starts it (Manual only if initially Disabled), loads a generated fixture key via ssh-add stdin and removes only that public identity. It never clears the entire agent. Context cleanup verifies baseline identities and restores service state; forced runner termination relies on disposable runner teardown. No developer-machine Windows service is changed. Linux uses an independent fixture agent and restores the original environment.

CLI/native desktop acceptance covers agent-only capture with the original key file unavailable, exact full-history offline restore, wrong/changed host rejection before authentication, missing/unloaded identities, a stopped Windows service, and timeout/cancellation without publication or staging remnants. CLI tests also prove no-overwrite and that explicit-key mode cannot use a loaded agent. Windows application processes inherit a deliberately invalid custom socket; successful authentication must use the standard native named pipe. Linux continues to honor its isolated socket. The fixture checks other loaded keys are unchanged.

The agent lifecycle helper passed locally on Linux, as did all 22 Git crate tests, workspace Clippy and fixture syntax checks. [Full native acceptance run 44471044085](https://github.com/hrishi072/repo-stealer/actions/runs/44471044085) passed on signed `f906a381d750b755258d91d7135d8c3cbb48ec02`. Both real native CLIs and WebKitGTK/WebView2 desktops executed the agent capture/restore, host rejection, unavailable/unloaded identity and cleanup cases; Windows also tested a stopped native service and poisoned inherited socket. Both Windows fixture contexts restored the original service status/startup and baseline identities. Quality/minimum Rust, 23 browser tests per OS, existing Git/LFS/provider/history/setup suites, installed/package checks, reciprocal recovery and staging cleanup also passed. No live hosting account or user key was used. Published alpha.7's historical test-coverage statements above remain accurate for that immutable release.

## Alpha.8 installer release checks (preparation)

The functional agent source passed [full native acceptance run 44471044085](https://github.com/hrishi072/repo-stealer/actions/runs/44471044085) on signed `f906a38`. The alpha.8 version candidate passes locked Cargo/npm/Tauri version alignment, both formatting scopes, workspace Clippy, 41 local release-mode Rust tests, frontend production build, 23 browser tests and fixture syntax checks. The root-only UDisks2 test remains in native CI rather than the unprivileged local suite. The signed alpha.8 tag repeats the complete Linux/Windows native CLI/UI/agent, LUKS/EFS, installer/version and reciprocal recovery gates before publication.

### Alpha.8 signed-tag acceptance

[Run 44474717064](https://github.com/hrishi072/repo-stealer/actions/runs/44474717064) passed all jobs on `c15875a3c29b14e57308bb885b88bd22bd6e4ef7`, including native Linux/Windows agent-only capture and full-history restore, wrong/changed host rejection, missing/unloaded identities, invalid inherited Windows socket, stopped native Windows service, cancellation/timeout cleanup and explicit-key/agent isolation. The complete existing storage/Git/HTTPS/LFS/provider/history/setup suites, 23 browser tests per OS, real WebKitGTK/WebView2 workflows, fresh desktop/CLI packages and installed/version checks, reciprocal backup recovery, signed-tag/version verification, publication and staging cleanup also passed. All four desktop and six CLI packages were downloaded into ignored `dist/releases/v0.1.0-alpha.8/` and independently matched the published SHA256SUMS. The temporary staging draft is absent.

## Alpha.9 record-library slice (native acceptance passed)

Local Rust tests cover encrypted cache identity/hash binding, optional-cache write failures after committed data, damaged/missing caches, misleading names, full-authentication corruption detection, cancellation and mixed-type filtering before pagination. All 25 browser tests pass, including record-aware cards/table actions, typed inspection, snapshot-only library/table/picker paging and lock/SSH regressions. Python native fixtures add explicit post-backup inspection, mixed-record legacy recovery, misleading-name routing, one selectable empty Git snapshot and actual restore. Reciprocal Git fixtures rebuild omitted cache metadata after cross-OS recovery. The new synthetic golden backup uses the unchanged container format; its contents/password are documented in tests/fixtures/README.md. Native Linux/Windows acceptance subsequently passed in the run below.

A local compatibility drill used the published alpha.8 Linux CLI to verify the new synthetic backup, open/verify an alpha.9 vault containing the optional cache, and produce a backup subsequently restored/reindexed by alpha.9. This confirms the cache does not require a critical-format upgrade. The full Linux/Windows matrix subsequently passed as recorded below.

The first alpha.9 Windows run passed Rust/cache tests but the native SSH fixture observed a leftover directory after an unloaded-agent refusal. Its diagnostic watcher opened transient output with ordinary Python read handles while the application deleted staging. Windows sharing rules can make that instrumentation interfere with deletion ([CreateFile sharing contract](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew)). The watcher is now Linux-only; Windows retains the same strict no-remnants assertion and bounded application hints, with synthetic filename-only diagnostics on failure. No automatic remnant deletion, waiting away the assertion, or product encryption/cancellation relaxation was added. The rerun below passed the unchanged cleanup assertions on both platforms.

[Full native run 44509317354](https://github.com/hrishi072/repo-stealer/actions/runs/44509317354) passed on SSH-signed source `6083fb0b740e2a469276024b8cb57bb9cbc7c16c`: quality/minimum Rust, native Linux/Windows CLI, real WebKitGTK/WebView2 desktop workflows, all 25 browser regressions per OS, encrypted-storage/Git/SSH/HTTPS/LFS/provider suites, desktop and CLI package checks, and both directions of reciprocal backup recovery. Both native desktops passed mixed-record legacy recovery, explicit inspection, misleading-name routing, Git-only picker selection and actual empty-repository restore. CI cleanup passed and the temporary staging draft is absent. This accepts only alpha.9 slice 1. Profiles/discovery/queue/results and remaining platform hardening/release gates stay open; no alpha.9 release was published.

## 2026-11-30 desktop redesign and refresh (native acceptance passed)

The browser suite adds three-theme/navigation/layout checks, sequential source refresh with per-row credentials, stop/failure behavior, fresh capture before read-only GitHub/GitLab comparison or migration preparation, failed-refresh suppression and independent bulk migration reviews/results. Engine tests check the selected vault binding under the dispatch mutex before a job is created. Native fixtures now exercise the new navigation and themes, two local refreshed captures after an added source commit, full-history restore equality, read-only fresh-source GitLab comparison and fresh-source new-migration preparation. Production frontend build, browser checks, Rust formatting, focused app tests and fixture syntax have been exercised locally; full native/package/reciprocal recovery acceptance remains pending CI.

The first redesign run [46406964290](https://github.com/hrishi072/repo-stealer/actions/runs/46406964290) passed quality, browser and native CLI suites, but the native desktop additions exposed two synchronization problems. Linux reached its second refresh-row input before the first add had reset the source-mode selector; the fixture now waits for the actual cleared form and added row. Windows failed inventory equality after a library search. Investigation found that archive search kept prior rows actionable while a replacement request was pending. A delayed-response browser regression reproduced that product defect before the fix. Archive rows and snapshot suggestions now bind displayed results to the current query/vault/job state, hiding stale actions immediately; archive load failures offer an explicit retry. Native restore checks wait for the exact requested card name and retain full source/restored inventory equality with diagnostic inventories on failure. The rerun must establish native acceptance; no restore verification or encryption check was relaxed.

The search-protected rerun passed the complete Windows desktop job, including bulk capture, exact refreshed-card restore equality, fresh-source GitLab comparison and migration preparation. Linux again stopped entering the second row after WebKit option-click selection. Source-mode selection in the fixture now uses the native HTMLSelectElement value setter plus the real change event, matching the existing input-fill strategy; it still runs React form handlers and real Rust capture/restore. Separately, a delayed SSH-discovery regression reproduced an edit being reverted by the new source adapter. Functional parent-state updates now preserve the latest selected key path. All 36 browser tests pass locally; native acceptance of this follow-up remains pending.

The next run passed Windows desktop again and Linux completed both reviewed bulk captures after the source-selector correction. Linux then timed out on a WebDriver rendered-heading-text match before restore. A local WebKitGTK 2.54 production-bundle probe confirmed that native input/change events update search queries and return the correct cards; CI uses WebKitGTK 2.50. The fixture now matches the exact snapshot title attribute, scrolls the card/button into view, and still performs a real click/restore with full inventory equality. A timeout emits bounded synthetic-only query/card/message/catalog-name diagnostics to distinguish display/scroll differences from a missing result. This is a fixture compatibility hypothesis until native acceptance passes, not a relaxed snapshot or restore assertion.

Final acceptance: [Full Linux/Windows acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/46412699695) passed all required jobs on SSH-signed `aac71fadd476bd432f3b91ad3df2a5607487294c`. This includes 36 browser tests on each OS, quality/minimum Rust, native Linux/Windows CLI and real WebKitGTK/WebView2 workflows, guided encrypted working storage, existing Git/SSH/HTTPS/LFS/provider/history suites, new bulk captures after an added source commit, exact-card full-history restore equality, fresh-source GitLab comparison and fresh-source migration preparation, desktop/CLI package checks and both directions of reciprocal backup recovery. Cleanup passed and all task-run staging drafts are absent. Four desktop preview installers were retained locally and independently matched their GitHub SHA-256 asset digests; provenance/checksums are in ignored `dist-desktop/preview-aac71fa/`. No alpha.9 tag or public installer release was created. Original profiles/discovery/durable-queue/results/platform release gates remain open.

## Encrypted profiles and durable queues (accepted)

New workflow tests cover immutable profile updates/tombstones, origin/revision binding, pause/continuation, cancellation, malformed latest records and an injected crash between publication and result recording. Browser regressions cover profile CRUD, credential/review invalidation, durable review/requeue and owned stop-and-lock. A synthetic workflow schema-1 backup fixture and native CLI/GUI/reciprocal recovery coverage are integrated. No queue/network work runs automatically after recovery.

Local proof: 52 workspace Rust tests passed with one privileged UDisks2 test excluded; 42 browser regressions, the production frontend build, root Clippy, both formatting scopes and fixture syntax checks pass. The published alpha.8 Linux CLI verifies `workflows-v1.rsbackup` and the restored vault; the new CLI reads its profile and reports the running intent as interrupted without execution. The desktop lockfile adds only the new internal workflow package; offline full metadata resolution stopped on an uncached Android-only dependency, while locked/no-deps validation passed. Native Linux/Windows host compilation subsequently passed in the acceptance run below. Delayed pre-lock status responses are discarded so decrypted workflow state cannot reappear after lock.

Native desktop acceptance caught queue creation incorrectly inheriting the saved queue's paused execution state. The engine regression now requires a completed save job, a paused/pending persisted queue and no workspace/capture side effect; only run requests map execution state onto job state. After the correction, [Full Linux/Windows acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/46475058049) passed on signed `d65c4af4d567a240ec772201f877a84274153cb1`: quality/minimum compiler, release-mode Rust suites, 42 browser tests per OS, both native desktops, encrypted CLI queue/cancellation/golden recovery, Git/SSH/HTTPS/LFS/provider/history/setup suites, all desktop/CLI packages, reciprocal workflow backups and cleanup. Linux DEB/AppImage and Windows NSIS native launches passed; RPM identity/payload checks passed. Fedora/openSUSE GUI coverage and remaining full-batch gates stay open. No alpha.9 release.

## Read-only discovery (accepted)

New unit/browser/TLS fixtures exercise cloud/prefix routes, explicit membership scope, ID/clone validation, unsafe and looping pagination, incomplete/denied/rate-limited reads, selected rows into a reviewed queue, stale-profile refusal before traffic, API/clone credential isolation and lock privacy. Native CLI and WebKitGTK/WebView2 acceptance are integrated in the full matrix. No live provider account is used. An existing engine test wait uses a bounded 60-second wall-clock deadline so concurrent debug Argon2 work does not falsely exhaust a 10-second fixture wait; production cancellation/timeout rules are unchanged.

[Full Linux/Windows acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/46488298667) passed on signed `d1ff0051f34fe232140ecc63ffd0a5d534beab43`, including 46 browser tests per OS, both native CLI adapters, real WebKitGTK/WebView2 profile/discovery/draft workflows, existing storage/Git/SSH/HTTPS/LFS/provider/history suites, CLI/desktop package checks, reciprocal recovery and cleanup. Local proof passed 55 Rust tests with the privileged integration test excluded, all 46 browser regressions, production build, Clippy/formatting and synthetic TLS discovery. Native fixtures caught DOM-result timing, exact-option loading with two profiles, and an obsolete first-panel selector; corrected waits/selectors preserve full result, recovery and no-start assertions. The stalled superseded run was force-cancelled and its own draft removed; final cleanup passed. No alpha.9 release.

## Readiness and platform hardening (acceptance pending)

See [diagnostics and native/RPM fixtures](READINESS-AND-HARDENING.md). Targeted Git checks cover cancellation/process reaping and plaintext refusal. New native cases cover missing tools, Unicode/nested Git paths, access/lock failures, real ENOSPC object/backup non-publication and recovery, and installed RPM webviews. Full native evidence remains pending; no relaxed encryption or extraction-only substitution is accepted.

## Alpha.9 final batch audit

[Full run 46649268471](https://github.com/hrishi072/repo-stealer/actions/runs/46649268471) passed on signed `04ba0bb`: all native Linux/Windows engine and desktop tests, 47 browser cases per OS, installed DEB/NSIS, extracted AppImage, Fedora/openSUSE installed RPM readiness/themes/encrypted backup-recovery, reciprocal fixtures and cleanup. Earlier pending statements above describe their increment stages. [The release audit](ALPHA9-RELEASE-AUDIT.md) maps all slices and format/credential boundaries. New release-manifest regressions require every CLI/desktop asset and reject wrong-version/extra/empty/nonregular/link inputs; the pre-push hook and both native jobs run these Python contracts. The tag run repeats acceptance before publishing.

## Alpha.9 publication verified — 2026-12-01

[alpha.9 release](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.9) targets signed source `58f9501`. The [signed-tag workflow](https://github.com/hrishi072/repo-stealer/actions/runs/46653548295) passed all jobs, including native Linux/Windows, installed Fedora/openSUSE RPM desktops, reciprocal recovery, exact package/version checks, signature verification and cleanup. Four desktop installers and six CLI packages were downloaded independently; all ten SHA-256 hashes matched SHA256SUMS (and available GitHub asset digests). Verification evidence is retained under ignored `dist/releases/v0.1.0-alpha.9/`. The final [release audit](ALPHA9-RELEASE-AUDIT.md) and ticket #6 record completion.
