//! Encrypted append-only workflow records. No saved credentials or auto replay.
mod queue;
mod records;
use anyhow::{ensure, Result};
pub use queue::{run, Control};
pub use records::{create_queue, get_queue, list, remove_profile, save_profile};
use repo_stealer_git::{RemoteUrl, SshHostKey, SshUrl};
use repo_stealer_migration::{Destination, Provider};
use repo_stealer_vault::{RecordInfo, RecordKind, SecretString};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const MAX_ITEMS: usize = 100;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Reference {
    pub id: String,
    pub revision: u32,
    pub sha256: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Profile {
    pub label: String,
    pub provider: Provider,
    pub instance: String,
    pub cloud: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Local,
    Https,
    Ssh,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Source {
    pub mode: Mode,
    pub location: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Draft {
    pub name: String,
    pub source: Source,
    pub include_lfs: bool,
    pub profile: Option<Reference>,
    pub previous_attempt: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ItemState {
    Pending,
    Running,
    Captured,
    Failed,
    Cancelled,
    NeedsReview,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum QueueState {
    Paused,
    Running,
    Completed,
    Failed,
    Stopped,
    NeedsReview,
    Interrupted,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Evidence {
    pub id: String,
    pub name: String,
    pub sha256: String,
    pub size: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QueueItem {
    pub attempt_id: String,
    pub draft: Draft,
    pub state: ItemState,
    pub snapshot: Option<Evidence>,
    pub failure: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Queue {
    pub label: String,
    pub state: QueueState,
    pub retry_of: Option<Reference>,
    pub items: Vec<QueueItem>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(
    rename_all = "snake_case",
    tag = "recordType",
    content = "data",
    deny_unknown_fields
)]
pub enum Data {
    ConnectionProfile(Option<Profile>),
    RefreshQueue(Queue),
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Record {
    pub schema: u32,
    pub id: String,
    pub revision: u32,
    pub previous_sha256: Option<String>,
    pub data: Data,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub reference: Reference,
    pub record: Record,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueSummary {
    pub reference: Reference,
    pub label: String,
    pub state: QueueState,
    pub captured: usize,
    pub total: usize,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unreadable {
    pub id: String,
    pub record_type: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub profiles: Vec<View>,
    pub queues: Vec<QueueSummary>,
    pub total_queues: usize,
    pub unreadable: Vec<Unreadable>,
}

// No Debug/Serialize: these inputs must never enter records or status reports.
pub struct Secret(zeroize::Zeroizing<String>);
impl Secret {
    pub fn into_password(mut self) -> Result<SecretString> {
        ensure!(
            !self.0.is_empty() && self.0.len() <= 4096,
            "Invalid vault passphrase"
        );
        Ok(SecretString::from(std::mem::take(&mut *self.0)))
    }
}
impl<'de> Deserialize<'de> for Secret {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        String::deserialize(d).map(|s| Self(zeroize::Zeroizing::new(s)))
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunInput {
    pub attempt_id: String,
    pub reviewed: Draft,
    pub username: Option<String>,
    pub token: Option<Secret>,
    pub ca_file: Option<String>,
    pub private_key: Option<String>,
    pub host_key: Option<SshHostKey>,
    #[serde(default)]
    pub host_confirmed: bool,
}
impl RunInput {
    pub fn local(attempt_id: String, reviewed: Draft) -> Self {
        Self {
            attempt_id,
            reviewed,
            username: None,
            token: None,
            ca_file: None,
            private_key: None,
            host_key: None,
            host_confirmed: false,
        }
    }
}
#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Request {
    Discover {
        profile: Reference,
        page: u32,
        token: Secret,
        ca_file: Option<String>,
    },
    SaveProfile {
        id: Option<String>,
        expected_revision: Option<u32>,
        label: String,
        provider: Provider,
        instance: Option<String>,
    },
    RemoveProfile {
        id: String,
        expected_revision: u32,
    },
    CreateQueue {
        label: String,
        items: Vec<Draft>,
        retry_of: Option<Reference>,
    },
    RunQueue {
        reference: Reference,
        inputs: Vec<RunInput>,
    },
}
impl Request {
    pub fn running(&self) -> bool {
        matches!(self, Self::RunQueue { .. })
    }
    pub fn cancellable(&self) -> bool {
        self.running() || matches!(self, Self::Discover { .. })
    }
    pub fn label(&self) -> &'static str {
        match self {
            Self::Discover { .. } => "Discover provider repositories",
            Self::SaveProfile { .. } => "Save encrypted connection profile",
            Self::RemoveProfile { .. } => "Remove connection profile",
            Self::CreateQueue { .. } => "Save encrypted refresh queue",
            Self::RunQueue { .. } => "Run durable refresh queue",
        }
    }
}
fn id() -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::getrandom(&mut bytes)
        .map_err(|_| anyhow::anyhow!("Cannot generate workflow identity"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
fn valid_id(value: &str) -> bool {
    value.len() == 32
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn valid_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn label(value: &str) -> Result<()> {
    ensure!(
        !value.trim().is_empty() && value.len() <= 120 && !value.chars().any(char::is_control),
        "Use a label of 1..120 bytes without control characters"
    );
    Ok(())
}
fn path(value: &str) -> Result<()> {
    ensure!(
        !value.is_empty()
            && value.len() <= 8192
            && !value.chars().any(char::is_control)
            && Path::new(value).is_absolute(),
        "Reselect an absolute local path on this computer"
    );
    Ok(())
}
fn validate_draft(d: &Draft) -> Result<()> {
    label(&d.name)?;
    ensure!(
        !d.name.starts_with("connection-profile-") && !d.name.starts_with("refresh-queue-"),
        "Choose a snapshot name outside the reserved workflow namespace"
    );
    if let Some(previous) = &d.previous_attempt {
        ensure!(valid_id(previous), "Invalid previous attempt");
    }
    if let Some(profile) = &d.profile {
        validate_reference(profile)?;
        ensure!(
            d.source.mode == Mode::Https,
            "Provider profiles bind HTTPS sources only; review SSH separately"
        );
    }
    match d.source.mode {
        Mode::Local => {
            ensure!(
                !d.source.location.is_empty()
                    && d.source.location.len() <= 8192
                    && !d.source.location.chars().any(char::is_control),
                "Invalid local source reference"
            );
        }
        Mode::Https => {
            RemoteUrl::parse(&d.source.location)?;
        }
        Mode::Ssh => {
            SshUrl::parse(&d.source.location)?;
            ensure!(!d.include_lfs, "SSH LFS capture is not supported");
        }
    }
    Ok(())
}
fn validate_reference(r: &Reference) -> Result<()> {
    ensure!(
        valid_id(&r.id) && valid_hash(&r.sha256) && r.revision <= 99999999,
        "Invalid workflow reference"
    );
    Ok(())
}
fn validate(record: &Record) -> Result<()> {
    ensure!(
        record.schema == 1 && valid_id(&record.id) && record.revision <= 99999999,
        "Unsupported workflow record"
    );
    ensure!(
        (record.revision == 0) == record.previous_sha256.is_none(),
        "Invalid workflow revision"
    );
    if let Some(hash) = &record.previous_sha256 {
        ensure!(valid_hash(hash), "Invalid previous record hash");
    }
    match &record.data {
        Data::ConnectionProfile(Some(p)) => {
            label(&p.label)?;
            let d = Destination::new(
                p.provider,
                if p.cloud { None } else { Some(&p.instance) },
                "fixture/repository",
            )?;
            ensure!(d.instance == p.instance, "Invalid profile instance");
        }
        Data::ConnectionProfile(None) => {}
        Data::RefreshQueue(q) => {
            label(&q.label)?;
            ensure!(
                (1..=MAX_ITEMS).contains(&q.items.len()),
                "Queue must have 1..100 items"
            );
            if let Some(r) = &q.retry_of {
                validate_reference(r)?;
            }
            let mut ids = std::collections::BTreeSet::new();
            let mut names = std::collections::BTreeSet::new();
            for item in &q.items {
                ensure!(
                    valid_id(&item.attempt_id)
                        && ids.insert(&item.attempt_id)
                        && names.insert(&item.draft.name),
                    "Duplicate queue item"
                );
                validate_draft(&item.draft)?;
                ensure!(
                    (item.state == ItemState::Captured) == item.snapshot.is_some(),
                    "Invalid capture evidence"
                );
                if let Some(e) = &item.snapshot {
                    ensure!(
                        valid_id(&e.id) && valid_hash(&e.sha256) && e.name == item.draft.name,
                        "Invalid capture evidence"
                    );
                }
                if let Some(f) = &item.failure {
                    ensure!(
                        [
                            "capture_failed",
                            "capture_cancelled",
                            "capture_outcome_unknown"
                        ]
                        .contains(&f.as_str()),
                        "Invalid failure code"
                    );
                }
            }
            ensure!(
                q.items
                    .iter()
                    .filter(|i| i.state == ItemState::Running)
                    .count()
                    <= 1,
                "Multiple running items"
            );
            if q.state == QueueState::Completed {
                ensure!(
                    q.items.iter().all(|i| i.state == ItemState::Captured),
                    "Incomplete queue cannot be successful"
                );
            }
        }
    }
    Ok(())
}
/// Recognize authenticated metadata only; never authorizes scheduling.
pub fn classify_record(bytes: &[u8]) -> Option<RecordInfo> {
    let record: Record = serde_json::from_slice(bytes).ok()?;
    validate(&record).ok()?;
    Some(RecordInfo::new(match record.data {
        Data::ConnectionProfile(_) => RecordKind::ConnectionProfile,
        Data::RefreshQueue(_) => RecordKind::RefreshQueue,
    }))
}
#[cfg(test)]
mod tests;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Discovery {
    pub profile: Reference,
    pub result: repo_stealer_migration::DiscoveryPage,
}
pub fn discover(
    vault: &repo_stealer_vault::Vault,
    reference: Reference,
    page: u32,
    mut token: Secret,
    ca_file: Option<String>,
    options: &repo_stealer_git::Options,
) -> Result<Discovery> {
    let profile = records::connection(vault, &reference)?;
    ensure!(
        !token.0.is_empty() && token.0.len() <= 4096 && !token.0.chars().any(char::is_control),
        "Invalid discovery credential"
    );
    if let Some(ca) = &ca_file {
        path(ca)?;
    }
    let access = repo_stealer_migration::Access {
        token: SecretString::from(std::mem::take(&mut *token.0)),
        git_username: None,
    };
    let result = repo_stealer_migration::discover(
        profile.provider,
        if profile.cloud {
            None
        } else {
            Some(&profile.instance)
        },
        page,
        &access,
        ca_file.as_deref().map(Path::new),
        options,
    )?;
    Ok(Discovery {
        profile: reference,
        result,
    })
}
