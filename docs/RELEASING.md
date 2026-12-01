# Git and automated releases

Repository: <https://github.com/hrishi072/repo-stealer> (private at creation). Local identity follows Clash of Bots: `hrishi072 <parundekarrushi@gmail.com>`, SSH commit/tag signing via the existing personal public key, remote alias `github.com-personal`. Settings are repository-local; global work identity is unchanged. The local allowed-signers file lives inside `.git`; a separate tracked `.github/allowed_signers` contains only the already-public maintainer key for release-tag verification. Private signing key bytes are never committed or uploaded to CI.

`.github/workflows/build-release.yml` runs on main pushes, pull requests and manual dispatch. It checks formatting, Clippy and Rust 1.88 minimum support; runs release-mode core/storage tests and real CLI tests natively on Ubuntu 22.04 and Windows Server 2022; packages executable assets; checks the DEB installation, RPM installation in Fedora/openSUSE containers and AppImage launch; and exchanges OS-generated encrypted fixtures to prove cross-platform recovery.

Main pushes verify builds. Because the account Actions artifact quota is exhausted, jobs transfer packages and synthetic fixtures using a temporary private draft release, deleted after the run; version-tagged runs publish final assets as GitHub Releases. No other repository artifacts or billing settings are changed. Publishing a signed version tag matching Cargo's workspace version automatically creates a GitHub prerelease only after quality, native build/package checks and bidirectional restore checks succeed. No personal token or signing key is needed by the pipeline: short-lived GITHUB_TOKEN permissions are scoped to staging/upload/download/publication/cleanup jobs; passphrases and application processes do not receive that token. Pull requests run native checks without draft uploads or cross-job fixture exchange. All action references are pinned to reviewed commit IDs. The AppImage tool is version-pinned at 1.9.1 and its download is SHA-256 checked before execution.

## Release cadence

Batch multiple related features and bug fixes into a milestone release. Routine fixes and test additions should land as signed, tested main-source increments. Publish installers when the user explicitly requests the release; do not create a tag for every small change. The [alpha.9 proposal](ALPHA9-PLAN.md) defines a combined readiness checklist: no alpha.9 tag while any agreed feature/fix or native acceptance gate remains incomplete.

Release steps:

```sh
# Update Cargo workspace version, lockfile and milestone docs; test and commit.
git tag -s v0.1.0-alpha.1 -m "Repo Stealer encrypted storage alpha"
git push origin main
git push origin v0.1.0-alpha.1
gh run list --workflow build-release.yml
```

Use a new version tag for subsequent releases; do not move signed published tags. Tags must exactly match `v` + the Cargo version; the desktop npm and Tauri versions must agree. The pipeline always marks these experimental releases as prereleases. Its asset checks require exactly four desktop and six CLI package names, including the portable tar/ZIP and CLI EXE, and include SHA256SUMS. Empty, nonregular, symlink, unexpected and wrong-version packages are refused; hashes stream in bounded memory. Version tags are signed locally; Windows Authenticode/package signing and binary attestations are not implemented.

Alpha.1/alpha.2 assets are terminal applications. Alpha.3 adds distinctly named Tauri desktop DEB/RPM/AppImage and Windows NSIS installers. Desktop native WebKitGTK/WebView2 workflow tests gate publication alongside the CLI checks; Windows MSI is not built. Linux builds use Ubuntu 22.04 as the glibc baseline. Windows builds use the native MSVC target on Windows Server 2022. Only x86_64 is packaged. Package checks establish the tested environments, not every Linux distribution or Windows version. No administrator access is required for the portable executable/vault itself; DEB/RPM installation uses normal package-manager permissions.

If publication fails after artifacts build, inspect the run and rerun the failed job after resolving the cause. Do not bypass failed storage/authentication tests or publish a release manually from an unverified partial matrix.

Public release assets are independently downloadable without Actions artifact storage. Linux AppImages may require `chmod +x` after download; the portable tar archive preserves executable mode. Temporary CI draft tags are not maintainer release tags and are never published. If a workflow is forcibly interrupted before cleanup, remove only its named `ci-staging-<run>-<attempt>` draft after confirming the run has ended.

## Verified first release

`v0.1.0-alpha.1` is published as a prerelease with six executable/package assets and SHA256SUMS. The signed tag resolves to `3eacf7fea3a40bca2cc9aa1cd2c21d95eb94dcd7`; GitHub reports the implementation commits as verified. [Release](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.1), [successful tagged workflow](https://github.com/hrishi072/repo-stealer/actions/runs/42484519465). The workflow removed its own temporary draft after publication.

## Git snapshot increment

The alpha.2 source adds verified encrypted workspaces and local full-history Git capture/restore. Native tests provision real disposable LUKS storage on Linux and initialize EFS on Windows; jobs exchange Git-containing backups in addition to the original storage fixture. Both native and reciprocal Git restore checks passed before tagging: https://github.com/hrishi072/repo-stealer/actions/runs/42488129629 . Installed Git 2.48+ is a runtime prerequisite for Git commands; packages do not bundle Git or provision user LUKS volumes. See GIT-SNAPSHOTS.md for supported filesystems and scope.

Published [v0.1.0-alpha.2](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.2) after the [signed-tag workflow](https://github.com/hrishi072/repo-stealer/actions/runs/42488695094) passed quality, native LUKS/EFS tests, reciprocal Git restores, all CLI packages, signature verification, publication and cleanup. Tag resolves to `b190f12`; implementation commits and the tag are signed with the existing personal SSH key.

## Desktop alpha.3 acceptance

[Main acceptance run 42626327189](https://github.com/hrishi072/repo-stealer/actions/runs/42626327189) passed the complete matrix. Desktop builds use locked standalone Cargo/npm dependencies. Linux DEB, custom prerelease-safe RPM and AppImage are named `repo-stealer-desktop-*`; Windows uses a current-user NSIS setup EXE. DEB package identity is distinct from the CLI. Native UI tests run before bundling; package tests install/launch DEB and NSIS, launch extracted AppImage and check RPM identity/digests. See TESTING.md for the precise matrix and remaining distribution coverage.

The signed alpha.3 tag repeated all acceptance jobs and [published](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.3) four UI assets alongside six CLI assets and SHA256SUMS. The [tagged workflow](https://github.com/hrishi072/repo-stealer/actions/runs/42627291642) passed signature/version verification, publication and staging cleanup. The immutable signed tag resolves to `10b066f79340dbe6524d843fbe73f76cac84aac9`. Application binaries/packages remain unsigned at the OS level; maintainer commits and version tags use the personal SSH signing key.

## HTTPS alpha.4 acceptance

The [complete main acceptance run](https://github.com/hrishi072/repo-stealer/actions/runs/42791025283) passed before tagging. Alpha.4 adds read-only HTTPS acquisition/UI, transient token/custom CA support, source-change detection, authenticated remote provenance and bounded external-content reporting. Native jobs exchange version-2 Git snapshots in both directions. Desktop workflows cover HTTPS/cancellation/report privacy and existing package launch gates; Linux policy tests enforce private tmpfs browser profiles with no disk fallback. Signed-tag publication repeats the matrix and retains four UI plus six CLI package assets and SHA256SUMS.

Published [v0.1.0-alpha.4](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.4) from signed tag commit `fe15b634700dfc2087c73f20481832515e58489f` after the [tagged workflow](https://github.com/hrishi072/repo-stealer/actions/runs/42792675341) passed all acceptance, signature/version, publication and cleanup gates. All ten downloaded package hashes matched SHA256SUMS. Source commits/tag are SSH-signed; application packages remain unsigned at the OS level.

Before bundling, CI runs `python scripts/package_desktop.py --clean-bundle` to remove generated installer outputs restored from old build caches. Compilation caches remain reusable, while every installer is freshly bundled for the selected version. Native startup and each installed-package smoke test compare the backend version with desktop/package.json before accepting the app. Duplicate package types still fail packaging; old packages are never silently renamed as the new release.

Native CLI jobs cache compiler/OS/lockfile-keyed release dependencies as desktop jobs do. Every restored build still runs the full tests and packaging; cached files do not substitute for acceptance. The signed-tag run can reuse compiled dependencies from main acceptance.

## Guarded migration alpha.5 publication

Signed [v0.1.0-alpha.5](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.5) targets `50039eb572a0b699624cbffea03ffea0d527c8b0`. The [tag workflow](https://github.com/hrishi072/repo-stealer/actions/runs/42837727670) passed every job, including native Linux/Windows guarded migration/UI acceptance, reciprocal recovery, fresh package/version checks, signature verification, publication and staging cleanup. The release contains four desktop and six CLI packages plus SHA256SUMS. Existing destinations are protected by the [new-private-only scope](GUARDED-MIGRATIONS.md). Source/tag signing is separate from OS installer signing; desktop RPM distro installation remains untested.

Post-publication verification on 2026-11-12 downloaded all ten packages into ignored `dist/releases/v0.1.0-alpha.5/` and independently matched every SHA-256 digest in SHA256SUMS. GitHub reports the tagged source commit signature valid, and the tagged run left no temporary staging draft.

## Alpha.6 LFS development acceptance

[Run 43167395183](https://github.com/hrishi072/repo-stealer/actions/runs/43167395183) passed every applicable job on `610598521c767c9fa6182852736d4cb7cc1ca879`: formatting/Clippy/minimum Rust, native Linux/Windows encrypted Git/LFS capture and offline restore, both-provider guarded migration/failure suites, 12 browser tests per OS, real WebKitGTK/WebView2 LFS capture and recovered-snapshot migration, fresh DEB/NSIS installation and extracted AppImage launch/version checks, RPM packaging/digests, and reciprocal Linux-to-Windows/Windows-to-Linux vault/Git/remote/LFS recovery. Temporary staging cleanup passed. Tests use disposable synthetic TLS services and real LUKS/EFS; no live provider writes are used. Desktop RPM installation on Fedora/openSUSE remains untested.

Version is aligned to `0.1.0-alpha.6` across Cargo/npm/Tauri and both lockfiles. The main acceptance workflow skipped publication at that stage. The signed-tag publication below followed it.

## Alpha.6 LFS publication

Signed [v0.1.0-alpha.6](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.6) targets `a71d9cef42f35d43dee332f6526abfc36e733579` and was published on 2026-11-12. The [signed-tag workflow](https://github.com/hrishi072/repo-stealer/actions/runs/43170426846) passed quality/minimum Rust, native Linux/Windows encryption and Git/LFS capture/restore/migration suites, 12 browser tests per OS, real WebKitGTK/WebView2 workflows, fresh DEB/NSIS installation and extracted AppImage launch/version checks, RPM packaging/digests, reciprocal vault/Git/remote/LFS recovery, tag/version verification, publication and temporary-draft cleanup.

Four desktop and six CLI package assets plus SHA256SUMS are available. LFS-aware Git manifest v3 requires alpha.6; existing v1/v2 and same-key backups remain supported. Source commits/tag are SSH-signed; installers are not OS code-signed. Desktop RPM packaging/digests passed; Fedora/openSUSE desktop RPM installation remains untested.

Post-publication verification on 2026-11-12 downloaded all ten package assets into ignored `dist/releases/v0.1.0-alpha.6/`; every SHA-256 matched the published SHA256SUMS. The tagged release workflow completed staging cleanup.

## Alpha.7 development acceptance and Actions account limit

[Run 43401806969](https://github.com/hrishi072/repo-stealer/actions/runs/43401806969) passed every application test/build/package job on `702500f94a1a55a6d42e754d16a0b0c51e0a8438`: quality/minimum Rust, native Linux/Windows engine and bounded LFS benchmarks, both-provider migration/failure checks, 12 browser tests per OS, real WebKitGTK/WebView2 workflows, installed DEB/NSIS and extracted AppImage launch/version checks, RPM packaging/digests and reciprocal vault/Git/remote/LFS recovery.

GitHub refused to start the cleanup job because recent payments failed or the account spending limit needed attention (provider annotation). No billing setting was changed. After the run ended, its verified private draft `ci-staging-43401806969-1` (release ID 444042258) was deleted manually and absence confirmed. The workflow conclusion is failure solely for that cleanup job; functional jobs are green.

Version is `0.1.0-alpha.7` across Cargo/npm/Tauri; no alpha.7 tag or release was created. Alpha.6 remains published. Resolve the account billing/spending-limit condition before another installer release; this task did not modify billing, publish from an incomplete release matrix or move a signed tag.

## Alpha.7 release retry blocked before runner allocation

A fresh manually dispatched [full release-check run](https://github.com/hrishi072/repo-stealer/actions/runs/43408484923) on `2bfbf92a5ac3c0bca117e4e6b1ddde340e6cc037` ended before any runner steps started. Staging and quality both received GitHub's account payment/spending-limit annotation; native Linux/Windows, desktop, interoperability and release jobs were skipped. This is an infrastructure block, not a new application test failure. No temporary staging draft was created (confirmed through the releases API), and no alpha.7 tag or release was created. Alpha.6 remains the published installer release.

**Local recheck:** Root and standalone desktop formatting, workspace Clippy, all 28 release-mode Rust tests, production UI compilation and all 12 browser tests passed. The local system Cargo has no rustup/toolchain selector, so the Rust 1.88 minimum-compiler check could not run locally; its previous native CI acceptance remains recorded below. These checks do not substitute for native EFS/LUKS, installed desktop or reciprocal recovery gates.

**Resume:** After the account billing/spending-limit problem is resolved, dispatch the full main acceptance workflow again. Require all applicable jobs including cleanup to pass, then create a signed release-preparation commit without `[skip ci]` and a signed `v0.1.0-alpha.7` tag. The tagged workflow must repeat the complete matrix before publication. Download all ten resulting packages and verify SHA256SUMS before recording publication. Billing settings were not changed; publication remains pending.

## Alpha.7 SSH acceptance and release preparation

[Full acceptance run 44466633504](https://github.com/hrishi072/repo-stealer/actions/runs/44466633504) passed on signed `d494ba263319360e54fdc5769399cdf9b27c50c6`, including native Linux/Windows SSH capture and desktop discovery/cancellation/restore, 23 browser tests per OS, encrypted setup, Git/HTTPS/LFS/provider/history suites, fresh desktop/CLI packaging and installed checks, reciprocal recovery and cleanup. Native Windows OpenSSH now receives its required `ProgramData` runtime environment; staged private keys use protected owner-only ACLs and verified EFS before key bytes. Host pinning and isolated configuration remain mandatory.

The signed alpha.7 tag repeats this complete matrix before automatic prerelease publication. Release notes cover guided storage/library/history/reconciliation, prompt HTTP cancellation and bounded LFS transfers as well as SSH. SSH-origin snapshots require alpha.7 readers; existing local/HTTPS/LFS snapshots and same-key backups remain supported. Desktop RPM distribution installation and native Windows agent authentication are not claimed by this acceptance.

## Alpha.7 publication

Signed [v0.1.0-alpha.7](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.7) targets `aa8ac055b6d9c53b0cc8305c5331760fa977bee5` and was published on 2026-11-19. The [tagged workflow](https://github.com/hrishi072/repo-stealer/actions/runs/44468237276) passed the complete Linux/Windows matrix, including native SSH capture/discovery/cancellation/restore, encrypted setup, Git/LFS/provider/history suites, desktop/CLI packages, reciprocal recovery, tag/version verification, publication and cleanup. All four desktop and six CLI packages were downloaded into ignored `dist/releases/v0.1.0-alpha.7/`; every SHA-256 matched SHA256SUMS. The main and tagged runs left no temporary staging draft.

Source/tag signing is separate from installer OS signing, which is not implemented. SSH-origin snapshots need alpha.7 or newer; existing local/HTTPS/LFS snapshots and same-key backups remain supported. Native Windows agent authentication and Fedora/openSUSE desktop RPM installation are not claimed by this matrix.

## Alpha.8 agent-fix release preparation

Alpha.8 includes the native Windows agent routing fix and Linux/Windows CLI/native GUI agent acceptance from signed `f906a38`, accepted by [run 44471044085](https://github.com/hrishi072/repo-stealer/actions/runs/44471044085). Cargo/npm/Tauri versions and both Cargo lockfiles are aligned to `0.1.0-alpha.8`. Local formatting/Clippy, 41 release-mode Rust tests, frontend production build, 23 browser tests, locked version metadata and fixture syntax checks passed. The signed-tag workflow must repeat full native acceptance before publication; final package verification and publication evidence follow after completion. No storage/snapshot/backup format changes are introduced.

## Alpha.8 publication

Signed [v0.1.0-alpha.8](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.8) targets `c15875a3c29b14e57308bb885b88bd22bd6e4ef7` and was published at 2026-11-19T06:57:32Z. The [signed-tag workflow](https://github.com/hrishi072/repo-stealer/actions/runs/44474717064) passed the full quality/minimum-Rust, native Linux/Windows CLI and WebKitGTK/WebView2 desktop, 23 browser tests per OS, agent lifecycle/failure/cancellation, guided encrypted setup, Git/HTTPS/LFS/provider/history, installer/version and reciprocal recovery matrix. Signature/version verification, publication and staging cleanup passed. Four desktop and six CLI packages plus SHA256SUMS are available. All four desktop and six CLI packages were downloaded into ignored `dist/releases/v0.1.0-alpha.8/` and independently matched the published SHA256SUMS. The temporary staging draft is absent.

Vault/snapshot/same-key backup formats are unchanged. Source commits/tag are SSH-signed; installers are not OS code-signed. Desktop RPM distribution installation remains outside this acceptance. Subsequent releases batch related features and fixes according to the release cadence above.

## Alpha.9 batch release audit

See [the final scope/compatibility and evidence audit](ALPHA9-RELEASE-AUDIT.md). All feature slices passed together in [native run 46649268471](https://github.com/hrishi072/repo-stealer/actions/runs/46649268471), including actual Fedora/openSUSE RPM desktops. The final signed-tag workflow must repeat the full matrix before publication; independently download and verify all ten hashes afterward. Track publication in ticket #6.

## Alpha.9 publication verified — 2026-12-01

[alpha.9 release](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.9) targets signed source `58f9501`. The [signed-tag workflow](https://github.com/hrishi072/repo-stealer/actions/runs/46653548295) passed all jobs, including native Linux/Windows, installed Fedora/openSUSE RPM desktops, reciprocal recovery, exact package/version checks, signature verification and cleanup. Four desktop installers and six CLI packages were downloaded independently; all ten SHA-256 hashes matched SHA256SUMS (and available GitHub asset digests). Verification evidence is retained under ignored `dist/releases/v0.1.0-alpha.9/`. The final [release audit](ALPHA9-RELEASE-AUDIT.md) and ticket #6 record completion.
