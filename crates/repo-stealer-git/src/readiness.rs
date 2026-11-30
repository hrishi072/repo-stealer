//! Advisory, explicit local checks; capture/restore still recheck every invariant.
use crate::{
    runner::{metadata_probe, runtime_environment, supported_version},
    ssh, Options, Workspace,
};
use anyhow::Result;
use serde::Serialize;
use std::{path::Path, process::Command};
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadinessCheck {
    pub id: String,
    pub state: String,
    pub code: String,
    pub message: String,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Readiness {
    pub schema: u32,
    pub checks: Vec<ReadinessCheck>,
    pub capture_ready: bool,
    pub available_bytes: Option<u64>,
}
fn check(id: &str, state: &str, code: &str, message: &str) -> ReadinessCheck {
    ReadinessCheck {
        id: id.into(),
        state: state.into(),
        code: code.into(),
        message: message.into(),
    }
}
fn probe(
    tool: &str,
    args: &[&str],
    agent: bool,
    options: &Options,
) -> Result<(Option<i32>, zeroize::Zeroizing<Vec<u8>>)> {
    let mut command = Command::new(if tool == "git" {
        tool.into()
    } else {
        ssh::executable(tool)
    });
    runtime_environment(&mut command);
    command.current_dir(std::env::temp_dir()).args(args);
    if agent {
        #[cfg(windows)]
        command.env("SSH_AUTH_SOCK", r"\\.\pipe\openssh-ssh-agent");
        #[cfg(not(windows))]
        if let Some(socket) = std::env::var_os("SSH_AUTH_SOCK") {
            command.env("SSH_AUTH_SOCK", socket);
        }
    }
    metadata_probe(command, options, !agent)
}
pub fn readiness(workspace: Option<&Path>, options: &Options) -> Result<Readiness> {
    options.check()?;
    let git = match probe("git", &["--version"], false, options) {
        Ok((Some(0), bytes)) if std::str::from_utf8(&bytes).is_ok_and(supported_version) => check(
            "git",
            "ready",
            "git_supported",
            "Git 2.48 or newer is available.",
        ),
        Ok((Some(0), _)) => check(
            "git",
            "blocked",
            "git_unsupported",
            "Install Git 2.48 or newer and restart the application.",
        ),
        _ => check(
            "git",
            "blocked",
            "git_unavailable",
            "Install Git 2.48 or newer on PATH and restart the application.",
        ),
    };
    options.check()?;
    let ssh=match probe("ssh",&["-V"],false,options) {
        Ok((Some(0),bytes)) if bytes.starts_with(b"OpenSSH_")=>check("ssh","ready","openssh_available","OpenSSH is available for explicit SSH capture."),
        _=>check("ssh","warning","openssh_unavailable","Install the OS OpenSSH client. Windows SSH uses System32/OpenSSH; HTTPS/local capture is independent."),
    };
    options.check()?;
    let scan = match probe("ssh-keyscan", &[], false, options) {
        Ok((_, bytes)) if bytes.starts_with(b"usage: ssh-keyscan") => check(
            "ssh_scan",
            "ready",
            "host_scan_available",
            "SSH host inspection is available; fingerprints still require independent review.",
        ),
        _ => check(
            "ssh_scan",
            "warning",
            "host_scan_unavailable",
            "Install the OS ssh-keyscan tool before inspecting SSH host keys.",
        ),
    };
    options.check()?;
    let agent=match probe("ssh-add",&["-l"],true,options) {
        Ok((Some(0),_))=>check("agent","ready","agent_has_identities","The selected native/session SSH agent reports identities. Repository authorization is checked during capture."),
        Ok((Some(1),_))=>check("agent","warning","agent_no_identities","Load the intended identity into the native Windows or Linux session agent, or choose an explicit private key."),
        _=>check("agent","warning","agent_unavailable","Start/unlock the intended SSH agent or choose an explicit private key. The app does not change services or load keys."),
    };
    options.check()?;
    let (storage,available_bytes)=match workspace {
        None=>(check("workspace","warning","workspace_not_selected","Select and verify LUKS-backed Linux or EFS-encrypted Windows working storage before Git capture/restore."),None),
        Some(path)=>match Workspace::open(path) {
            Ok(work)=>(check("workspace","ready","workspace_verified","Working storage passed OS encryption, empty-file write and child-inheritance checks."),free_bytes(work.root())),
            Err(_)=>(check("workspace","blocked","workspace_not_verified","Reselect/unlock encrypted working storage and check directory permissions. Plaintext fallback is refused."),None),
        },
    };
    let space=match available_bytes {
        Some(n) if n<256*1024*1024=>check("space","warning","space_low","Less than 256 MiB is available. Free space on the working volume and allow room for full history and LFS; no size guarantee is inferred."),
        Some(_)=>check("space","ready","space_observed","Free space was observed on verified working storage. Repository/LFS size and vault/backup destination capacity still need separate allowance."),
        None=>check("space","warning","space_unknown","Free space is unavailable until working storage verifies. Check workspace, vault and backup destination capacity before large operations."),
    };
    options.check()?;
    let capture_ready = git.state == "ready" && storage.state == "ready";
    Ok(Readiness {
        schema: 1,
        checks: vec![git, ssh, scan, agent, storage, space],
        capture_ready,
        available_bytes,
    })
}
#[cfg(target_os = "linux")]
fn free_bytes(path: &Path) -> Option<u64> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stat = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: NUL-terminated path and writable, correctly aligned output storage.
    if unsafe { libc::statvfs(path.as_ptr(), stat.as_mut_ptr()) } != 0 {
        return None;
    }
    let stat = unsafe { stat.assume_init() };
    stat.f_bavail.checked_mul(stat.f_frsize)
}
#[cfg(windows)]
fn free_bytes(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    let path: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut available = 0;
    // SAFETY: Live NUL-terminated path and writable u64 output, other outputs optional.
    if unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
            path.as_ptr(),
            &mut available,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    } == 0
    {
        None
    } else {
        Some(available)
    }
}
#[cfg(not(any(target_os = "linux", windows)))]
fn free_bytes(_: &Path) -> Option<u64> {
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancelled_readiness_never_probes_and_plaintext_is_not_ready() {
        let options = Options::default();
        options
            .cancelled
            .store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(readiness(None, &options).is_err());
        let directory = tempfile::tempdir().unwrap();
        let report = readiness(Some(directory.path()), &Options::default()).unwrap();
        assert!(!report.capture_ready);
        assert!(report
            .checks
            .iter()
            .any(|c| c.code == "workspace_not_verified"));
        let json = serde_json::to_string(&report).unwrap();
        assert!(!json.contains(directory.path().to_str().unwrap()));
        assert!(!json.contains("SHA256:"));
    }
}
