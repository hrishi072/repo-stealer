# Read-only provider repository discovery

Alpha.9 development now includes bounded discovery through encrypted connection profiles. [Full Linux/Windows acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/46488298667) passed on SSH-signed `d1ff0051f34fe232140ecc63ffd0a5d534beab43`. Alpha.8 remains the published release; remaining readiness/platform gates must pass before a combined alpha.9 release.

## Desktop workflow

1. Save a GitHub or GitLab cloud/self-hosted connection in **Settings → Connection profiles**.
2. Open **Transfers → Refresh & bulk → Refresh archives → Find repositories on a saved connection**.
3. Choose a connection and enter a transient API token and optional absolute PEM CA path. **Read first page** reads membership metadata only. No Git capture or migration starts.
4. Review repository paths, stable provider IDs, archive/unavailable status and HTTPS/SSH clone URLs. Filter the current page or explicitly read another page with a fresh token. The filter searches only the displayed page, not the whole hosting account. Up to 100 selected repositories can span reviewed pages.
5. Choose a snapshot prefix, HTTPS or SSH and optional HTTPS LFS, then **Add selected to refresh draft**. Review/edit the generated names and coordinates and **Save encrypted queue**. The queue still requires a separate run review with fresh clone credentials or SSH host-fingerprint approval.

Discovery API credentials never become Git credentials. SSH URLs can use a different host/port; they carry no saved trust, CA or key path and require normal independent host inspection at execution. SSH drafts do not bind an HTTPS provider profile. SSH LFS remains unsupported. Disabled/pending-deletion repositories cannot be selected. Archive status is shown, rather than implying archive membership is clone permission.

Errors and rate limits are incomplete observations, not an empty account. Safe, previously reviewed selections remain available after a read failure. There is no background retry, automatic traversal, capture, destination creation or existing-repository write. Retry explicitly; rate-limit retry-after seconds are displayed. Connection changes invalidate discovery credentials/results. Lock clears metadata and delayed status responses cannot repopulate it.

## Scope and bounds

GitHub uses `GET /user/repos`, with owner/collaborator/organization-member affiliation and stable full-name ordering. GitHub.com uses `https://api.github.com`; GHES uses the selected HTTPS root plus `api/v3/`. GitLab uses `GET /projects?membership=true`, ordered by ID; both cloud and self-hosted roots use `api/v4/`. Instance prefixes remain part of both API and HTTPS clone validation. These are token-visible membership listings, not a global public-project scan, permission escalation or proof that every account repository is visible.

Each explicit read returns at most 50 rows, at most 2 MiB JSON, and page 1–100 (up to 5,000 positions). A full page without verified continuation is marked incomplete. Continuing past the limit is refused. No arbitrary provider URL is dispatched: API page URLs are locally constructed, HTTPS redirects are refused, next-page relations must advance by exactly one, all pagination links retain endpoint/origin/query scope, duplicates/conflicting headers are rejected, and request cancellation/timeout use the existing API client's no-retry path.

Repository IDs, canonical paths, duplicate identities, required flags and clone URLs are validated before a page is exposed. HTTPS clone URLs must match the selected instance and repository. SSH paths must match the canonical repository; SSH hostname/trust remains a separate explicit decision. Malformed/unsupported rows reject the whole page. Existing canonical-path restrictions apply (ASCII path components, two components for GitHub; nested GitLab groups allowed).

Listing pages can change between requests. Selected source coordinates are a reviewed capture proposal, not a provider-ID reservation or a point-in-time account inventory. At capture time, the existing Git implementation validates the source URL and actual Git history; it does not re-query the discovery ID. Refresh the listing if identity/path changes are suspected. Search across all account repositories, keyset pagination, GitHub App installation-token enumeration and unattended discovery are separate extensions.

## Storage and CLI

Discovery results are transient allowlisted metadata in Rust/renderer memory, cleared on lock. Only explicitly saved queue source/name/LFS/profile bindings become ordinary encrypted workflow records and travel in same-key backups. Tokens, CA paths, SSH trust and raw API bodies never enter those records. No catalog, workflow-envelope or backup format change is introduced.

The CLI shares the same profile-bound service:

```sh
repo-stealer workflows apply VAULT --secrets-stdin
```

Stdin envelope: `{"vault_passphrase":"...","request":{"kind":"discover","profile":{"id":"...","revision":0,"sha256":"..."},"page":1,"token":"...","caFile":null}}`. It explicitly prints decrypted normalized metadata; do not put credentials in argv, environment variables or plaintext files. No workspace is required and `--work-root` is refused. Incomplete reads print their fixed issue code and exit nonzero. Ctrl-C cancels the owned read. A stale/removed profile reference fails before network traffic.

## Verification

Pure Rust cases cover fixed cloud/prefixed routing, membership scope, untrusted clone URLs, duplicate IDs/paths, SSH identity mismatch and missing/hostile/conflicting/looping/over-limit pagination. Browser cases cover selected pages into durable drafts, token separation, SSH trust separation, incomplete/rate-limited reads and no automatic retry. Synthetic TLS fixtures run both adapters with prefix roots, authentication errors, body limits, redirects, malformed data and stale profiles before traffic. Native WebKitGTK/WebView2 fixtures exercise the actual profile → discovery → reviewed saved queue path. Local validation passed 55 Rust tests (one privileged test excluded), 46 browser regressions, Clippy, formatting, production build and synthetic TLS cases. [Full Linux/Windows acceptance](https://github.com/hrishi072/repo-stealer/actions/runs/46488298667) passed on signed `d1ff0051f34fe232140ecc63ffd0a5d534beab43`: minimum compiler/quality, release-mode Rust suites, 46 browser tests per OS, native CLI and both real webviews, encrypted Git/LFS/SSH/provider/history/setup suites, CLI/desktop packages, reciprocal backup recovery and cleanup. DEB/NSIS installed launches and extracted AppImage launch passed; RPM identity/payload checks passed. Fedora/openSUSE native GUI RPM coverage and the remaining full-batch gates stay open. No live account or every-self-hosted-version compatibility is claimed.

API contracts: [GitHub authenticated repository listing](https://docs.github.com/en/rest/repos/repos#list-repositories-for-the-authenticated-user), [GitLab projects](https://docs.gitlab.com/api/projects/#list-all-projects). Provider token permissions, Git clone access and guarded destination write authorization remain separate.
