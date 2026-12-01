# Readiness diagnostics and platform hardening

Alpha.9 includes these diagnostics and hardening; full native and RPM acceptance passed. No release is authorized by a readiness report alone: the complete batch, native package gates and signed-tag checks must pass first.

## Explicit checks

Open **Settings → Readiness diagnostics → Check readiness**, or run:

```sh
repo-stealer readiness
repo-stealer readiness --work-root ENCRYPTED_ROOT
```

The desktop and CLI share `repo-stealer-git` checks. No vault unlock, provider credentials or network request is required. A report lists fixed codes/actions for Git 2.48+, the OS OpenSSH client, ssh-keyscan, native Windows/session Linux agent availability, the selected working folder and free space. Agent identity output is discarded; fingerprints, labels, paths, key material and arbitrary tool output are omitted from the report. Version/help probes use a sanitized environment, bounded output and five-second deadlines with process-tree cancellation. Checks never start services, load keys, approve hosts or install tools.

Workspace readiness invokes the same OS encryption and empty-child write/inheritance verification used by capture. Linux requires supported ext4/XFS on LUKS; Windows requires EFS and child inheritance. No marker, BitLocker-only substitution, permission override or plaintext fallback is introduced. An unselected/unavailable workspace is explicit. Low space (less than 256 MiB) is advisory, not a size estimate: full Git history, optional LFS, vault writes and backup destinations need separate capacity allowances. Free space is reported only for verified working storage.

`captureReady` means Git and working-storage prerequisites passed at that moment for local/HTTPS capture. It does not prove remote authorization, SSH host trust, available private-key/agent access, repository consistency or enough space for a particular operation. SSH warnings can coexist with local/HTTPS readiness. Existing capture/restore preflight remains authoritative. The CLI exits nonzero if capture prerequisites fail, after printing JSON; it can still diagnose metadata-only usage without a workspace. Reports are transient and clear on lock/another operation. There is no browser preference/database or backup-format change.

## Native hardening acceptance

`test_readiness.py` checks missing tools under a sanitized PATH, plaintext workspace refusal, real encrypted-workspace write/inheritance/free-space checks, Unicode source/destination names, nested paths below classic Windows path limits, Windows source locks or Linux write denial, independent Git inventory equality and staging cleanup. Existing private-key/native-agent, space/quote/8.3, cancellation, queue recovery and lock-privacy cases remain mandatory.

`test_storage_limits.py` confines actual disk-full tests to a new 8 MiB tmpfs on Linux or a disposable 32 MiB NTFS VHD on Windows. It verifies volume size before filling it, tests failed encrypted object and backup publication, unchanged committed catalog/objects, permission/locked-file refusal, preserved authenticated data and successful writes after capacity returns. Linux unmounts and Windows detaches the owned volume in `finally`. It never selects/formats an existing disk or fills the host filesystem. These privileged fixture operations run only in disposable native CI; application paths gain no bypass.

## Desktop RPM gate

The RPM test installs the exact CI desktop RPM with dependency resolution in Fedora 43 and openSUSE Leap 16.0 containers. The installed executable runs as an unprivileged user under a 1600×1200, 96-DPI Xvfb display, D-Bus and the distro WebKit driver. The fixture asserts unit display scale: openSUSE WebKit pointer coordinates were offset at Xvfb’s default fractional scale. This configures the virtual test display, not product rendering. The shared native harness checks real IPC, all themes, readiness and an encrypted vault/backup/recovery/lock roundtrip. The same enhanced installed-package smoke runs for DEB, extracted AppImage and Windows NSIS. This does not claim FUSE execution or OS desktop integration beyond the tested environment.

The containers contain copied test inputs, without host-workspace or Docker-socket mounts. They have private shared memory/runtime directories; only the test container's seccomp policy is relaxed to permit nested WebKit sandbox namespaces. Product sandbox settings are preserved. Runtime shared libraries must resolve through the RPM; test-only dependencies provide automation/Xvfb. Linux desktop packages declare the Git minimum as well as existing storage/SSH requirements. The RPM also requires a DejaVu sans font package (Fedora/openSUSE names differ): the minimal openSUSE image has no fonts, causing zero-width text-only controls despite successful IPC. The native harness checks actual text metrics before interaction. Fonts resolve through the product RPM dependency, not a test-only font install. Installer signatures remain distinct from signed source commits.

## Acceptance status

Implementation passed 57 local Rust tests (one privileged exclusion), 47 browser regressions, Clippy/formatting, production build and fixture syntax checks. [Full native run 46649268471](https://github.com/hrishi072/repo-stealer/actions/runs/46649268471) passed on signed `04ba0bb`, covering Linux/Windows engine and real desktops, installed DEB/extracted AppImage/NSIS, Fedora/openSUSE RPM webviews and reciprocal encrypted recovery. The readiness/platform increment is accepted. The complete alpha.9 batch is published in [alpha.9 release](https://github.com/hrishi072/repo-stealer/releases/tag/v0.1.0-alpha.9); the [signed-tag workflow](https://github.com/hrishi072/repo-stealer/actions/runs/46653548295), ten independent downloaded hashes and cleanup passed.
