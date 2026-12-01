# Read-only verified ancestry planner — alpha.10 development

Open **Transfers → Compare**, choose an archived snapshot (or explicitly capture a new source first), select GitHub/GitLab and the existing destination, then enable **Verify full Git ancestry** before preparing the read-only plan. Cloud and validated self-hosted/prefixed instances reuse existing provider adapters. Fresh source capture is a separately requested archive write; ancestry analysis itself does not publish or change a vault record.

CLI:

```sh
repo-stealer migration plan VAULT SNAPSHOT --provider github --repository OWNER/REPO \
  --work-root ENCRYPTED_ROOT --verify-ancestry --secrets-stdin
```

Existing `--instance`, `--username`, `--ca-file`, anonymous read and timeout/cancellation controls remain available. `--verify-ancestry` is accepted only for `migration plan`; it cannot enable `execute-new` or any existing-repository execution. Stdin credentials follow the existing vault-passphrase/token envelope. CLI JSON is explicit decrypted metadata on stdout; it contains no token. The checkbox/flag is off by default.

## What is verified

The provider preflight reuses the authenticated source metadata from this restore rather than re-reading a potentially large archive.

1. Authenticate and fully restore the source snapshot **offline before provider traffic**, preserving existing format, object, LFS-if-archived and encrypted workspace checks. Empty or detached source HEAD is allowed; source live-server freshness is not inferred from an archive.
2. Run existing read-only provider identity/permission/policy and repeated ref observations. Missing/denied metadata is never an empty repository or proof of unprotected refs.
3. Check the 512 combined branch/tag bound, acquire the destination's full advertised Git history without checkout, submodules or LFS smudging, then inspect/fsck it and match its complete refs/HEAD to the original observation. Incompatible object formats are refused. Existing source/destination worktrees are never used for graph queries.
4. Query two owned, verified temporary object stores through a query-only repository with fixed internal relative alternates. Alternates supplied by a user archive or remote remain forbidden. No fetch of local paths or global Git configuration/credential helper is enabled.
5. Re-observe destination refs and API repository/actor identity after graph work and again read refs after the final API observations. A changed identity/ref set, unavailable fetch or failed graph clears ancestry rows and returns fixed blockers. Cancellation remains cancellation, not a successful empty plan. OS/filesystem/name-resolution work has no instant-cancellation guarantee.

All temporary history, query files and transient HTTPS credentials remain under verified LUKS/ext4/XFS or Windows EFS storage and are removed after the operation. Large Git histories still require download time and sufficient storage. The 512 limit bounds the portable ref set, not history size or an overall transfer-size guarantee. No plaintext fallback is introduced.

## Classifications

| Result | Meaning |
| --- | --- |
| `unchanged` | Source and destination have the identical ref object ID. |
| `create_candidate` | Source branch/tag is absent at the observed destination; this is not write approval. |
| `fast_forward_candidate` | Destination branch tip is an ancestor of the source tip, verified from complete commit graphs. |
| `destination_ahead_preserve` | Source branch tip is an ancestor of the destination tip. |
| `diverged_preserve` | Different branch tips share history; neither is an ancestor of the other. |
| `unrelated_preserve` | Verified complete branch histories have no common ancestor. Missing/corrupt objects are not classified as unrelated. |
| `destination_only_preserve` | Ref exists only at destination. No deletion is proposed. |
| `tag_conflict_preserve` | Existing tag object IDs differ, including annotated tags with the same peeled commit. No replacement is proposed. |
| `unsupported_branch_object` | A branch tip is not a commit; no ancestry/update claim is made. |

The source summary says `verified_git_object_graph` after successful offline source verification, even if destination analysis later returns blockers/no rows. Destination graph classification is available only in successful returned rows; check blockers and warnings. Policy listings and API roles are not per-ref write permission. Every report retains `executionSupported: false` and `writeAuthorization: unproven`.

## Limits and privacy

Heads/tags only; nonportable host/internal refs are excluded from classification. SHA-1 and SHA-256 graph queries are supported when source and destination formats match; an empty remote cloned with a different/unknown object format is conservatively refused. Remote LFS payload availability is not checked by graph analysis. Existing tag equality compares tag object IDs without peeling away tag identity. No ancestry result authorizes creation, push, deletion, CI execution, metadata changes or policy bypass.

Reports and rows are transient and cleared on lock; the renderer reloads rows when verification mode/counts change, including results with the same observation timestamp/fingerprint. No token, key/CA path or SSH trust is saved. Plans are not durable sync intents or post-crash execution instructions. Future guarded sync uses a separately reviewed plan and execution lifecycle; do not replay this report as a write operation.

The light preview remains compatible and fast: it authenticates the source manifest and observes refs, but explicitly leaves graph ancestry unverified. Neither mode modifies a remote repository. Plan command completion means a report is available; blockers can still make comparisons unavailable.
