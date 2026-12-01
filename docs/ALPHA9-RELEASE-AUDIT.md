# Alpha.9 release audit — 2026-12-01

Batch audit and publication: passed. The signed-tag workflow, all ten independent downloaded package hashes and staging cleanup passed. No product feature scope is added during this audit.

## Batch acceptance

| Agreed slice | Implementation and proof |
| --- | --- |
| Record-aware library/picker | Authenticated types, unknown/corrupt records visible, Git-only actions, filtering before pagination and disposable encrypted cache. Unit/browser/native mixed-record and recovered-fixture tests. |
| Clean UI/themes and refresh/comparison | Home, grouped navigation, Light/Dark/AMOLED, preview-only host differences, source refresh before migration and per-destination review. Browser plus both native desktop workflows. |
| Encrypted connection profiles | Revision/source binding, edit/remove, no durable credentials/trust, lock clearing and portable recovery. Workflow unit/browser/native and reciprocal fixture tests. |
| Bounded discovery | GitHub/GHES and GitLab cloud/prefixed adapters, stable identity/clone coordinates, hostile pagination/credentials/rate limits and explicit selection into a draft. API fixtures, browser and both webviews. Current-page filtering, 50 rows/read, 100 pages and 100 selections are explicit limits. |
| Durable bulk refresh/results | 100-item serial queues, immutable intent/results, no-overwrite/stale-review gates, pause/owned cancellation/stop-and-lock, crash ambiguity, explicit requeue and no restored execution. Deterministic unit fault tests, CLI/browser/native and cross-OS queue recovery. |
| Readiness/platform hardening | Shared cancellable tool/storage diagnostics; Unicode/path/access, actual bounded ENOSPC, SSH agent and lock/privacy regressions. Real LUKS/EFS; installed DEB/NSIS, extracted AppImage and Fedora 43/Leap 16.0 RPM vault/backup roundtrip. |

[Full run 46649268471](https://github.com/hrishi072/repo-stealer/actions/runs/46649268471) passed on signed `04ba0bb` and covers all slices together: quality/minimum Rust, Linux/Windows native CLI and actual desktop workflows, 47 browser cases per OS, fresh packages, both distro RPMs, reciprocal recovery and cleanup. The next commit `094e9e7` changes Markdown only. The release audit changes release metadata/checks/docs; the signed-tag run must repeat the full matrix on its exact commit.

The source/tests were checked against the acceptance rows: `repo-stealer-library`, `repo-stealer-workflows`, provider discovery and readiness modules; browser regressions; native CLI/desktop, storage-limit, SSH/LFS/provider and reciprocal fixtures. Earlier increment evidence remains linked in [the batch plan](ALPHA9-PLAN.md).

## Compatibility and scope

Critical vault/catalog/Git/backup formats remain unchanged. Workflow schema 1 records are ordinary encrypted objects; the disposable type cache is excluded from backups. Committed portable/mixed-record/workflow golden fixtures and reciprocal recovery remain gates. Prior alpha.8 reader compatibility drills are recorded in [workflow docs](CONNECTIONS-AND-QUEUES.md) and [record-library docs](RECORD-LIBRARY.md).

Credentials, API results and SSH trust remain transient; no restored queue auto-runs. Existing destinations remain protected. Refresh means a new archive, and comparison is read-only. Automatic bulk destination creation, existing-repository sync writes, issue/PR metadata, organization/group creation, SSH LFS and automatic retry/resume/rollback stay outside alpha.9. Synthetic provider fixtures do not establish every self-hosted-version/live-account compatibility. Supported x86_64 and LUKS/EFS requirements remain explicit.

## Release checks

The audit found and corrected stale alpha.8 release notes and a packaging-gate weakness: extension-only checks could let desktop assets hide missing CLI packages. `release_checksums.py` now requires exactly four desktop plus six CLI names, checks all root/standalone desktop/npm/lock/Tauri versions against the tag, rejects extra/empty/nonregular/link assets and hashes streams with bounded memory. Local fixture regressions run through the hook and CI on both OSes. Native package version/identity/installed launch checks remain mandatory.

The private [delivery board](https://github.com/users/hrishi072/projects/4/views/2) tracks implementation acceptance in #1–#5/#7 and final publication in [#6](https://github.com/hrishi072/repo-stealer/issues/6). Close #6 only after tag CI, ten independent hashes and cleanup pass. OS installer signing, FUSE execution and independent security review are not claimed.

## Publication evidence

Published [alpha.9 release](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.9) from SSH-signed tag `v0.1.0-alpha.9`, source `58f9501010f091d427b3c4a826bf9614deb9a292`. The [signed-tag workflow](https://github.com/hrishi072/repo-stealer/actions/runs/46653548295) passed quality, both native CLI/desktop matrices, both distro RPM desktop gates, reciprocal recovery, exact-name/version package validation, tag verification, publication and cleanup. Four GUI installers plus six CLI packages and SHA256SUMS are available.

On 2026-12-01, all ten published packages were independently downloaded and matched SHA256SUMS using `sha256sum --check`; their digests also matched GitHub asset digests when present. Local evidence is retained in ignored `dist/releases/v0.1.0-alpha.9/VERIFIED.json`. The run's temporary staging draft is absent. Ticket #6 and the alpha.9 milestone are complete. No OS code signing or additional compatibility claim is implied.
