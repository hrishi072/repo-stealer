//! Git capture/restore and guarded new-repository transfer in OS-verified encrypted storage.
mod remote;
mod repository;
mod runner;
mod workspace;

pub use remote::{
    capture_remote, capture_ssh, observe_remote, Advertisement, CaptureProvenance, Credentials,
    ExternalInventory, RemoteUrl,
};
pub use repository::{capture, is_snapshot_record, restore, snapshot_refs, SnapshotRefs};
pub use runner::Options;
pub use workspace::{Encryption, Workspace};

mod transfer;
pub use transfer::VerifiedTransfer;

mod lfs;
pub use lfs::LfsObject;

mod lfs_pool;

mod lfs_http;

mod ssh;
pub use ssh::{inspect_ssh_host, SshHostKey, SshIdentity, SshUrl};

#[cfg(windows)]
mod ssh_windows;

mod readiness;
pub use readiness::{readiness, Readiness, ReadinessCheck};

mod ancestry;
pub use ancestry::VerifiedAncestry;
