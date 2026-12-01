# Development and delivery

Track work on the private [Repo Stealer delivery board](https://github.com/users/hrishi072/projects/4), linked to this repository. Issues record acceptance criteria, priorities and evidence. The alpha.9 milestone holds the complete batch; individual fixes do not trigger releases. Status moves from Backlog → Ready → In progress → In review → Done. In review means implementation exists but required native/platform evidence is still pending. P0 blocks testing/release, P1 is the current batch and P2 is later scope.

## Install the local pre-push gate

After cloning on Linux or Windows (Git for Windows), install Python 3, Rust with rustfmt/Clippy, Node/npm, Git and the desktop development dependencies. Install frontend dependencies with `npm --prefix apps/desktop ci`, then run:

```sh
python scripts/install_hooks.py
```

The installer sets this checkout's `core.hooksPath` to the tracked `.githooks` directory. It refuses to replace another configured hook path. It does not modify identity or signing keys. Keep personal Git identity and SSH signing configured; sign commits before pushing. For SSH verification, configure `gpg.ssh.allowedSignersFile` to an absolute path to a trusted public-key allowlist. The tracked `.github/allowed_signers` contains the owner key; additional contributors need their trusted signer added deliberately. Hook installation does not add trust or generate keys. Git does not automatically install hooks on clone, so every contributor must run this setup once.

A normal `git push` invokes checks before uploading refs. The hook requires a clean worktree matching every pushed commit's tree and verifies new commit/tag signatures. It rejects dirty or different-tree pushes because otherwise passing tests would not describe the uploaded code. Deleting refs needs no build. Do not bypass the hook.

The gate runs checksum-pinned actionlint, Python fixture/hook regressions and syntax checks, workspace and desktop formatting, Clippy, release-mode Rust tests, the frontend production build and browser tests. Actionlint downloads into ignored `.dev-tools` on first use; Linux and Windows x86_64 are supported. Optional shellcheck/pyflakes integrations are disabled so those tools are not hidden prerequisites. A successful result is cached in Git's private directory for the exact source tree, Python/OS and Git/Rust/Node/npm versions. A failed run never writes a success receipt. New source or toolchain changes rerun the gate.

If `RS_ENCRYPTED_PARENT` points to supported, verified LUKS/EFS storage, the hook also runs the native readiness/path fixture against the release CLI. The hook builds that executable explicitly before the native fixture. Without this setting, the hook explicitly leaves encrypted/native checks to CI; it never creates a plaintext substitute.

## CI remains authoritative

Local tests cannot prove Windows behavior from Linux, privileged storage failure recovery, installed WebKit/WebView2 integration or distribution dependencies. The full workflow still requires both native OSes, real LUKS/EFS, bounded ENOSPC fixtures, desktop package installation, Fedora/openSUSE RPM smoke and reciprocal archive recovery. Workflow lint and fixture contracts also run in CI. A green hook reduces avoidable failures; it does not replace those gates.

For a failing run, record its job/step and root cause on the corresponding issue, add a regression at the responsible layer and run the hook before pushing a signed fix. Move tickets to Done only after their acceptance evidence passes. Alpha.9 passed the full batch, signed-tag workflow and independent downloaded hashes; see [the release audit](ALPHA9-RELEASE-AUDIT.md). Future releases follow the same combined-batch gates.
