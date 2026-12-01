//! Platform-independent desktop service. No renderer access to vault keys,
//! arbitrary shell execution, or implicit filesystem exports.
#[cfg(target_os = "linux")]
mod protected_storage;
use repo_stealer_git::{
    capture, capture_remote, capture_ssh, restore, CaptureProvenance, Credentials, Options,
    RemoteUrl, Workspace,
};
pub use repo_stealer_git::{inspect_ssh_host, SshHostKey};
pub use repo_stealer_migration::HistoryPage;
use repo_stealer_vault::{SecretString, Vault};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::{SystemTime, UNIX_EPOCH},
};

/// Zeroize owned passphrase input even when readiness validation rejects a job.
/// No Debug or Serialize implementation: inputs must never become status data.
pub struct Passphrase(zeroize::Zeroizing<String>);
impl From<&str> for Passphrase {
    fn from(value: &str) -> Self {
        Self(zeroize::Zeroizing::new(value.to_owned()))
    }
}
impl<'de> Deserialize<'de> for Passphrase {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self(zeroize::Zeroizing::new(value)))
    }
}

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Action {
    CheckReadiness,
    Workflow {
        request: repo_stealer_workflows::Request,
    },
    CreateVault {
        path: String,
        passphrase: Passphrase,
    },
    UnlockVault {
        path: String,
        passphrase: Passphrase,
    },
    CheckWorkspace {
        path: String,
        create: bool,
    },
    CreateProtectedWorkspace {
        image_path: String,
        capacity_gib: u64,
        passphrase: Passphrase,
    },
    OpenProtectedWorkspace {
        image_path: String,
        passphrase: Passphrase,
    },
    CloseProtectedWorkspace,
    CreateDefaultWorkspace,
    CaptureLocal {
        name: String,
        source: String,
        #[serde(default)]
        include_lfs: bool,
    },
    CaptureSsh {
        name: String,
        url: String,
        private_key: Option<String>,
        host_key: repo_stealer_git::SshHostKey,
    },
    CaptureRemote {
        name: String,
        url: String,
        username: Option<String>,
        token: Option<Passphrase>,
        ca_file: Option<String>,
        #[serde(default)]
        include_lfs: bool,
    },
    PreparePlan {
        name: String,
        #[serde(default)]
        verify_ancestry: bool,
        provider: repo_stealer_migration::Provider,
        instance: Option<String>,
        repository: String,
        token: Option<Passphrase>,
        username: Option<String>,
        ca_file: Option<String>,
    },
    PrepareNewMigration {
        name: String,
        provider: repo_stealer_migration::Provider,
        instance: Option<String>,
        repository: String,
        token: Passphrase,
        username: Option<String>,
        ca_file: Option<String>,
    },
    ExecuteNewMigration {
        plan_id: String,
        confirmation: String,
        token: Passphrase,
        username: Option<String>,
        ca_file: Option<String>,
    },
    InspectRecordTypes,
    InspectMigration {
        plan_id: String,
    },
    ReconcileMigration {
        plan_id: String,
        token: Passphrase,
        username: Option<String>,
        ca_file: Option<String>,
    },
    RestoreGit {
        name: String,
        destination: String,
    },
    CreateBackup {
        destination: String,
    },
    VerifyBackup {
        path: String,
        passphrase: Passphrase,
    },
    RestoreBackup {
        path: String,
        destination: String,
        passphrase: Passphrase,
    },
}

impl Action {
    fn label(&self) -> &'static str {
        match self {
            Self::CheckReadiness => "Check local readiness",
            Self::Workflow { request } => request.label(),
            Self::InspectRecordTypes => "Inspect encrypted record types",
            Self::CreateVault { .. } => "Create encrypted vault",
            Self::UnlockVault { .. } => "Unlock vault",
            Self::CheckWorkspace { .. } => "Verify encrypted workspace",
            Self::CreateProtectedWorkspace { .. } => "Create protected working storage",
            Self::OpenProtectedWorkspace { .. } => "Unlock protected working storage",
            Self::CloseProtectedWorkspace => "Lock protected working storage",
            Self::CreateDefaultWorkspace => "Create encrypted working folder",
            Self::CaptureLocal { .. } => "Capture repository",
            Self::CaptureRemote { .. } => "Capture HTTPS repository",
            Self::CaptureSsh { .. } => "Capture SSH repository",
            Self::PreparePlan { .. } => "Prepare read-only migration plan",
            Self::PrepareNewMigration { .. } => "Review new private migration",
            Self::ExecuteNewMigration { .. } => "Migrate to new private repository",
            Self::InspectMigration { .. } => "Read encrypted migration receipts",
            Self::ReconcileMigration { .. } => "Observe migration destination",
            Self::RestoreGit { .. } => "Restore Git repository",
            Self::CreateBackup { .. } => "Create encrypted backup",
            Self::VerifyBackup { .. } => "Verify encrypted backup",
            Self::RestoreBackup { .. } => "Restore encrypted backup",
        }
    }
    fn cancellable(&self) -> bool {
        if let Self::Workflow { request } = self {
            return request.cancellable();
        }
        matches!(
            self,
            Self::CheckReadiness
                | Self::InspectRecordTypes
                | Self::CaptureLocal { .. }
                | Self::CaptureRemote { .. }
                | Self::CaptureSsh { .. }
                | Self::RestoreGit { .. }
                | Self::PreparePlan { .. }
                | Self::PrepareNewMigration { .. }
                | Self::ExecuteNewMigration { .. }
                | Self::ReconcileMigration { .. }
        )
    }
    fn needs_vault(&self) -> bool {
        if matches!(self, Self::Workflow { .. }) {
            return true;
        }
        matches!(
            self,
            Self::InspectRecordTypes
                | Self::CaptureLocal { .. }
                | Self::CaptureRemote { .. }
                | Self::CaptureSsh { .. }
                | Self::RestoreGit { .. }
                | Self::PreparePlan { .. }
                | Self::PrepareNewMigration { .. }
                | Self::ExecuteNewMigration { .. }
                | Self::ReconcileMigration { .. }
                | Self::CreateBackup { .. }
                | Self::InspectMigration { .. }
        )
    }
    fn needs_locked(&self) -> bool {
        matches!(
            self,
            Self::CreateVault { .. } | Self::UnlockVault { .. } | Self::RestoreBackup { .. }
        )
    }
    fn needs_workspace(&self) -> bool {
        if let Self::Workflow { request } = self {
            return request.running();
        }
        matches!(
            self,
            Self::CaptureLocal { .. }
                | Self::CaptureRemote { .. }
                | Self::CaptureSsh { .. }
                | Self::RestoreGit { .. }
                | Self::PreparePlan { .. }
                | Self::PrepareNewMigration { .. }
                | Self::ExecuteNewMigration { .. }
                | Self::ReconcileMigration { .. }
        )
    }
}

pub use repo_stealer_library::{Item, ItemPage};
pub use repo_stealer_workflows::{Overview as WorkflowOverview, View as WorkflowView};
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultStatus {
    pub path: String,
    pub item_count: usize,
    pub total_bytes: u64,
    pub record_index_saved: bool,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceStatus {
    pub path: String,
    pub encryption: String,
    pub container: Option<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSetup {
    pub recommended_image: Option<String>,
    pub service_available: bool,
    pub container_exists: bool,
}
pub fn workspace_setup() -> WorkspaceSetup {
    #[cfg(target_os = "linux")]
    {
        let path = protected_storage::recommended_image();
        let container_exists = path.as_ref().is_some_and(|p| p.is_file());
        WorkspaceSetup {
            recommended_image: path.map(|p| p.to_string_lossy().into()),
            service_available: protected_storage::available(),
            container_exists,
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        WorkspaceSetup {
            recommended_image: None,
            service_available: cfg!(windows),
            container_exists: false,
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: u64,
    pub label: String,
    pub state: String,
    pub phase: String,
    pub started_at: u64,
    pub finished_at: Option<u64>,
    pub error: Option<String>,
    pub cancellable: bool,
    pub result: Option<CaptureProvenance>,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub version: String,
    pub platform: String,
    pub vault: Option<VaultStatus>,
    pub workspace: Option<WorkspaceStatus>,
    pub busy: bool,
    pub jobs: Vec<Job>,
    pub remote_capture: bool,
    pub workflow: Option<repo_stealer_workflows::View>,
    pub discovery: Option<repo_stealer_workflows::Discovery>,
    pub readiness: Option<repo_stealer_git::Readiness>,
    pub plan: Option<repo_stealer_migration::Summary>,
    pub new_migration: Option<repo_stealer_migration::NewPlan>,
    pub migration_result: Option<repo_stealer_migration::ExecutionReport>,
    pub migration_history: Option<repo_stealer_migration::MigrationHistory>,
}

struct Inner {
    vault: Option<Vault>,
    summary: Option<VaultStatus>,
    workspace: Option<WorkspaceStatus>,
    jobs: Vec<Job>,
    next_id: u64,
    busy: bool,
    cancelled: Option<Arc<AtomicBool>>,
    queue_control: Option<Arc<repo_stealer_workflows::Control>>,
    workflow: Option<repo_stealer_workflows::View>,
    discovery: Option<repo_stealer_workflows::Discovery>,
    readiness: Option<repo_stealer_git::Readiness>,
    plan: Option<repo_stealer_migration::Plan>,
    new_migration: Option<repo_stealer_migration::NewPlan>,
    migration_result: Option<repo_stealer_migration::ExecutionReport>,
    migration_history: Option<repo_stealer_migration::MigrationHistory>,
}

pub struct Engine {
    inner: Mutex<Inner>,
}
impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}
impl Engine {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Inner {
                vault: None,
                summary: None,
                workspace: None,
                jobs: vec![],
                next_id: 1,
                busy: false,
                cancelled: None,
                queue_control: None,
                workflow: None,
                discovery: None,
                readiness: None,
                plan: None,
                new_migration: None,
                migration_result: None,
                migration_history: None,
            }),
        }
    }
    pub fn status(&self) -> Result<Status, String> {
        let inner = self
            .inner
            .lock()
            .map_err(|_| "application state unavailable")?;
        Ok(Status {
            version: env!("CARGO_PKG_VERSION").into(),
            platform: std::env::consts::OS.into(),
            vault: inner.summary.clone(),
            workspace: inner.workspace.clone(),
            busy: inner.busy,
            jobs: inner.jobs.clone(),
            remote_capture: true,
            workflow: inner.workflow.clone(),
            discovery: inner.discovery.clone(),
            readiness: inner.readiness.clone(),
            plan: inner.plan.as_ref().map(|p| p.summary.clone()),
            new_migration: inner.new_migration.clone(),
            migration_result: inner.migration_result.clone(),
            migration_history: inner.migration_history.clone(),
        })
    }
    pub fn lock(&self) -> Result<(), String> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| "application state unavailable")?;
        if inner.busy {
            return Err("Finish or cancel the active job before locking the vault.".into());
        }
        inner.plan = None;
        inner.new_migration = None;
        inner.migration_result = None;
        inner.migration_history = None;
        inner.vault = None;
        inner.summary = None;
        inner.workflow = None;
        inner.discovery = None;
        inner.readiness = None;
        // The generic activity trail can remain visible while locked, but
        // origin URLs and inventory are decrypted snapshot metadata.
        for job in &mut inner.jobs {
            job.result = None;
        }
        Ok(())
    }
    pub fn workflows(
        &self,
        offset: usize,
        limit: usize,
    ) -> Result<repo_stealer_workflows::Overview, String> {
        let inner = self
            .inner
            .lock()
            .map_err(|_| "application state unavailable")?;
        repo_stealer_workflows::list(
            inner
                .vault
                .as_ref()
                .ok_or("Unlock a vault and wait for the active job")?,
            offset,
            limit,
        )
        .map_err(|_| "Workflow records unavailable. Inspect the vault before retrying.".into())
    }
    pub fn refresh_queue(&self, id: &str) -> Result<repo_stealer_workflows::View, String> {
        let inner = self
            .inner
            .lock()
            .map_err(|_| "application state unavailable")?;
        repo_stealer_workflows::get_queue(
            inner
                .vault
                .as_ref()
                .ok_or("Unlock a vault and wait for the active job")?,
            id,
        )
        .map_err(|_| "Queue unreadable or unsupported. No older revision was substituted.".into())
    }
    pub fn pause_queue(&self, expected_job: u64) -> Result<(), String> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| "application state unavailable")?;
        if !inner.busy || inner.jobs.first().is_none_or(|j| j.id != expected_job) {
            return Err("Queue job changed.".into());
        }
        inner
            .queue_control
            .as_ref()
            .ok_or("No refresh queue is running")?
            .pause()
            .map_err(|_| "Queue control unavailable")?;
        if let Some(job) = inner.jobs.first_mut() {
            job.phase = "Pausing after the claimed capture…".into();
        }
        Ok(())
    }
    pub fn items(&self, query: &str, offset: usize, limit: usize) -> Result<ItemPage, String> {
        self.record_items(query, offset, limit, false)
    }
    pub fn record_items(
        &self,
        query: &str,
        offset: usize,
        limit: usize,
        snapshots_only: bool,
    ) -> Result<ItemPage, String> {
        let inner = self
            .inner
            .lock()
            .map_err(|_| "application state unavailable")?;
        let vault = inner
            .vault
            .as_ref()
            .ok_or("Unlock a vault and wait for the active job to finish.")?;
        repo_stealer_library::items(vault, query, offset, limit, snapshots_only)
            .map_err(|_| "Invalid item query.".into())
    }
    pub fn migration_history(
        &self,
        offset: usize,
        limit: usize,
    ) -> Result<repo_stealer_migration::HistoryPage, String> {
        let inner = self
            .inner
            .lock()
            .map_err(|_| "application state unavailable")?;
        let vault = inner
            .vault
            .as_ref()
            .ok_or("Unlock a vault and wait for the active job to finish.")?;
        repo_stealer_migration::history(vault, offset, limit)
            .map_err(|_| "Cannot read migration history.".into())
    }
    pub fn plan_rows(&self, query: &str, offset: usize, limit: usize) -> Result<PlanPage, String> {
        if query.len() > 256 || !(1..=100).contains(&limit) {
            return Err("Invalid plan query.".into());
        }
        let inner = self
            .inner
            .lock()
            .map_err(|_| "application state unavailable")?;
        if inner.summary.is_none() {
            return Err("Unlock a vault first.".into());
        }
        let plan = inner
            .plan
            .as_ref()
            .ok_or("Prepare a migration plan first.")?;
        let query = query.to_lowercase();
        let matches: Vec<_> = plan
            .rows
            .iter()
            .filter(|row| row.name.to_lowercase().contains(&query))
            .collect();
        Ok(PlanPage {
            total: matches.len(),
            rows: matches
                .into_iter()
                .skip(offset)
                .take(limit)
                .cloned()
                .collect(),
        })
    }
    pub fn cancel(&self) -> Result<(), String> {
        self.cancel_owned(None)
    }
    pub fn cancel_owned(&self, expected_job: Option<u64>) -> Result<(), String> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| "application state unavailable")?;
        if expected_job
            .is_some_and(|id| !inner.busy || inner.jobs.first().is_none_or(|j| j.id != id))
        {
            return Err("Job changed; cancellation refused.".into());
        }
        let flag = inner
            .cancelled
            .as_ref()
            .ok_or("No cancellable Git job is running.")?;
        flag.store(true, Ordering::Relaxed);
        if let Some(job) = inner.jobs.first_mut() {
            job.phase = "Cancelling safely…".into();
        }
        Ok(())
    }
    pub fn start(self: &Arc<Self>, action: Action) -> Result<u64, String> {
        self.start_bound(action, None)
    }
    /// Check the selected vault while holding the same lock that reserves the
    /// job. Multi-step renderer workflows cannot dispatch into a changed vault.
    pub fn start_in_vault(self: &Arc<Self>, action: Action, expected: &str) -> Result<u64, String> {
        self.start_bound(action, Some(expected))
    }
    fn start_bound(
        self: &Arc<Self>,
        action: Action,
        expected: Option<&str>,
    ) -> Result<u64, String> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| "application state unavailable")?;
        if expected
            .is_some_and(|path| inner.summary.as_ref().map(|v| v.path.as_str()) != Some(path))
        {
            return Err("Vault changed. Review the workflow again.".into());
        }
        if inner.busy {
            return Err("Another operation is already running.".into());
        }
        if action.needs_vault() && inner.vault.is_none() {
            return Err("Unlock a vault first.".into());
        }
        if action.needs_locked() && inner.vault.is_some() {
            return Err("Lock the current vault before opening or restoring another.".into());
        }
        if action.needs_workspace() && inner.workspace.is_none() {
            return Err("Verify encrypted Git working storage first.".into());
        }
        if matches!(action, Action::PreparePlan { .. }) {
            inner.plan = None;
        }
        if matches!(
            action,
            Action::PrepareNewMigration { .. } | Action::ExecuteNewMigration { .. }
        ) {
            inner.new_migration = None;
            inner.migration_result = None;
        }
        if matches!(
            action,
            Action::InspectMigration { .. } | Action::ReconcileMigration { .. }
        ) {
            inner.migration_history = None;
        }
        inner.readiness = None;
        let running_queue = matches!(&action, Action::Workflow { request } if request.running());
        let queue_control = Arc::new(repo_stealer_workflows::Control::default());
        inner.queue_control = if running_queue {
            Some(queue_control.clone())
        } else {
            None
        };
        if matches!(action, Action::Workflow { .. }) {
            inner.workflow = None;
            inner.discovery = None;
        }
        let id = inner.next_id;
        inner.next_id += 1;
        let flag = Arc::new(AtomicBool::new(false));
        inner.jobs.insert(
            0,
            Job {
                id,
                label: action.label().into(),
                state: "running".into(),
                phase: "Preparing operation".into(),
                started_at: now(),
                finished_at: None,
                error: None,
                cancellable: action.cancellable(),
                result: None,
            },
        );
        inner.jobs.truncate(20);
        inner.busy = true;
        inner.cancelled = if action.cancellable() {
            Some(flag.clone())
        } else {
            None
        };
        let vault = inner.vault.take();
        let path = inner.summary.as_ref().map(|s| s.path.clone());
        let workspace = inner.workspace.clone();
        drop(inner);
        let engine = self.clone();
        std::thread::spawn(move || {
            let mut vault = vault;
            let mut path = path;
            let mut workspace = workspace;
            let progress_engine = engine.clone();
            let options = Options {
                cancelled: flag.clone(),
                progress: Some(Arc::new(move |phase| progress_engine.phase(id, phase))),
                ..Options::default()
            };
            let result = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let changed = |view: &repo_stealer_workflows::View| {
                    if let Ok(mut inner) = engine.inner.lock() {
                        inner.workflow = Some(view.clone());
                    }
                };
                perform(
                    action,
                    &mut vault,
                    &mut path,
                    &mut workspace,
                    &options,
                    &queue_control,
                    &changed,
                )
            })) {
                Ok(result) => result,
                Err(_) => {
                    vault = None;
                    path = None;
                    Err(
                        "The operation stopped unexpectedly. Reopen your vault before retrying."
                            .into(),
                    )
                }
            };
            if let Ok(mut inner) = engine.inner.lock() {
                inner.summary = vault
                    .as_ref()
                    .map(|v| summarize(v, path.as_deref().unwrap_or_default()));
                inner.vault = vault;
                if inner.vault.is_none() {
                    inner.plan = None;
                    inner.new_migration = None;
                    inner.migration_result = None;
                    inner.migration_history = None;
                }
                inner.workspace = workspace;
                inner.busy = false;
                inner.cancelled = None;
                inner.queue_control = None;
                let workflow_state = match &result {
                    Ok(Outcome::Workflow(view)) if running_queue => {
                        if let repo_stealer_workflows::Data::RefreshQueue(queue) = &view.record.data
                        {
                            Some(queue.state.clone())
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                let result = result.and_then(|outcome| match outcome {
                    Outcome::Readiness(report)=>{inner.readiness=Some(*report);Ok(None)},
                    Outcome::Discovery(page)=>{let valid=page.result.issue.is_none();inner.discovery=Some(*page);if valid {Ok(None)}else{Err("Discovery incomplete. Review the issue and retry explicitly.".into())}},
                    Outcome::Workflow(view)=>{inner.workflow=Some(*view);Ok(None)},
                    Outcome::History(record) => {inner.migration_history = Some(*record); Ok(None)},
                    Outcome::Done => Ok(None),
                    Outcome::Capture(report) => Ok(Some(report)),
                    Outcome::Plan(plan) => { inner.plan=Some(*plan);Ok(None) },
                    Outcome::NewMigration(plan)=>{inner.new_migration=Some(*plan);Ok(None)},
                    Outcome::Migration(report)=>{let verified=report.state=="verified";inner.migration_result=Some(report);if verified {Ok(None)}else{Err("Migration needs attention. Inspect the encrypted receipts; do not retry the consumed plan.".into())}}
                });
                if inner.vault.is_none() {
                    inner.workflow = None;
                    inner.discovery = None;
                }
                if let Some(job) = inner.jobs.iter_mut().find(|job| job.id == id) {
                    job.finished_at = Some(now());
                    match result {
                        Ok(result) => {
                            job.result = result;
                            job.state = "completed".into();
                            job.phase = "Completed".into();
                        }
                        Err(error) => {
                            job.state = if flag.load(Ordering::Relaxed) {
                                "cancelled"
                            } else {
                                "failed"
                            }
                            .into();
                            job.phase = if job.state == "cancelled" {
                                "Cancelled"
                            } else {
                                "Operation failed"
                            }
                            .into();
                            job.error = Some(error.chars().take(2000).collect());
                        }
                    }
                }
                if let Some(state) = workflow_state {
                    use repo_stealer_workflows::QueueState;
                    if let Some(job) = inner.jobs.iter_mut().find(|job| job.id == id) {
                        match state {
                            QueueState::Completed => {}
                            QueueState::Paused => {
                                job.state = if flag.load(Ordering::Relaxed) {
                                    "cancelled"
                                } else {
                                    "paused"
                                }
                                .into();
                                job.phase =
                                    "Queue paused; explicit review required to continue".into();
                            }
                            QueueState::Stopped => {
                                job.state = "cancelled".into();
                                job.phase = "Queue stopped; completed snapshots preserved".into();
                            }
                            _ => {
                                job.state = "failed".into();
                                job.error=Some("Queue needs review. Inspect its encrypted results; do not replay an uncertain attempt.".into());
                            }
                        }
                    }
                }
            }
        });
        Ok(id)
    }
    fn phase(&self, id: u64, phase: &str) {
        if let Ok(mut inner) = self.inner.lock() {
            if let Some(job) = inner.jobs.iter_mut().find(|j| j.id == id) {
                job.phase = phase.into();
            }
        }
    }
}

#[derive(Serialize)]
pub struct PlanPage {
    pub rows: Vec<repo_stealer_migration::Row>,
    pub total: usize,
}
enum Outcome {
    Readiness(Box<repo_stealer_git::Readiness>),
    Discovery(Box<repo_stealer_workflows::Discovery>),
    Workflow(Box<repo_stealer_workflows::View>),
    History(Box<repo_stealer_migration::MigrationHistory>),
    NewMigration(Box<repo_stealer_migration::NewPlan>),
    Migration(repo_stealer_migration::ExecutionReport),
    Done,
    Capture(CaptureProvenance),
    Plan(Box<repo_stealer_migration::Plan>),
}

fn perform(
    action: Action,
    vault: &mut Option<Vault>,
    path: &mut Option<String>,
    workspace: &mut Option<WorkspaceStatus>,
    options: &Options,
    queue_control: &repo_stealer_workflows::Control,
    changed: &dyn Fn(&repo_stealer_workflows::View),
) -> Result<Outcome, String> {
    let result = || -> Result<Outcome, Box<dyn std::error::Error + Send + Sync>> {
        match action {
            Action::CheckReadiness => {
                return Ok(Outcome::Readiness(Box::new(repo_stealer_git::readiness(
                    workspace.as_ref().map(|w| Path::new(&w.path)),
                    options,
                )?)));
            }
            Action::Workflow { request } => {
                use repo_stealer_workflows::{create_queue, remove_profile, save_profile, Request};
                let vault = vault.as_mut().ok_or("Unlock a vault first")?;
                let view = match request {
                    Request::Discover {
                        profile,
                        page,
                        token,
                        ca_file,
                    } => {
                        return Ok(Outcome::Discovery(Box::new(
                            repo_stealer_workflows::discover(
                                vault, profile, page, token, ca_file, options,
                            )?,
                        )));
                    }
                    Request::SaveProfile {
                        id,
                        expected_revision,
                        label,
                        provider,
                        instance,
                    } => save_profile(
                        vault,
                        id.as_deref(),
                        expected_revision,
                        label,
                        provider,
                        instance.as_deref(),
                    )?,
                    Request::RemoveProfile {
                        id,
                        expected_revision,
                    } => remove_profile(vault, &id, expected_revision)?,
                    Request::CreateQueue {
                        label,
                        items,
                        retry_of,
                    } => create_queue(vault, label, items, retry_of)?,
                    Request::RunQueue { reference, inputs } => {
                        let root = Workspace::open(Path::new(
                            &workspace.as_ref().ok_or("workspace required")?.path,
                        ))?;
                        repo_stealer_workflows::run(
                            vault,
                            &reference,
                            inputs,
                            &root,
                            options,
                            queue_control,
                            changed,
                        )?
                    }
                };
                return Ok(Outcome::Workflow(Box::new(view)));
            }
            Action::InspectRecordTypes => {
                repo_stealer_library::inspect_types(
                    vault.as_mut().ok_or("Unlock a vault first.")?,
                    options,
                )?;
            }
            Action::CreateVault {
                path: value,
                passphrase,
            } => {
                *vault = Some(Vault::create(&checked_path(&value)?, secret(passphrase)?)?);
                *path = Some(value);
            }
            Action::UnlockVault {
                path: value,
                passphrase,
            } => {
                *vault = Some(Vault::open(&checked_path(&value)?, secret(passphrase)?)?);
                *path = Some(value);
            }
            Action::CheckWorkspace { path, create } => {
                let verified = if create {
                    Workspace::init(&checked_path(&path)?)?
                } else {
                    Workspace::open(&checked_path(&path)?)?
                };
                *workspace = Some(WorkspaceStatus {
                    path: verified.root().to_string_lossy().into(),
                    encryption: format!("{:?}", verified.encryption()),
                    container: None,
                });
            }
            Action::CreateProtectedWorkspace {
                image_path,
                capacity_gib,
                passphrase,
            } => {
                #[cfg(target_os = "linux")]
                {
                    let image = checked_path(&image_path)?;
                    if let Some(progress) = &options.progress {
                        progress(
                            "Creating encrypted container; check the system authorization dialog",
                        );
                    }
                    let verified = protected_storage::create(&image, capacity_gib, &passphrase.0)?;
                    *workspace = Some(WorkspaceStatus {
                        path: verified.root().to_string_lossy().into(),
                        encryption: format!("{:?}", verified.encryption()),
                        container: Some(image_path),
                    });
                }
                #[cfg(not(target_os = "linux"))]
                {
                    let _ = (image_path, capacity_gib, passphrase);
                    return Err("Container setup is available on Linux. Use the encrypted-folder option on Windows.".into());
                }
            }
            Action::OpenProtectedWorkspace {
                image_path,
                passphrase,
            } => {
                #[cfg(target_os = "linux")]
                {
                    if let Some(progress) = &options.progress {
                        progress(
                            "Unlocking protected storage; check the system authorization dialog",
                        );
                    }
                    let verified =
                        protected_storage::open(&checked_path(&image_path)?, &passphrase.0)?;
                    *workspace = Some(WorkspaceStatus {
                        path: verified.root().to_string_lossy().into(),
                        encryption: format!("{:?}", verified.encryption()),
                        container: Some(image_path),
                    });
                }
                #[cfg(not(target_os = "linux"))]
                {
                    let _ = (image_path, passphrase);
                    return Err("Container unlock is available on Linux.".into());
                }
            }
            Action::CloseProtectedWorkspace => {
                #[cfg(target_os = "linux")]
                {
                    let image = workspace
                        .as_ref()
                        .and_then(|w| w.container.as_ref())
                        .ok_or("No app-managed container is selected.")?;
                    protected_storage::close(&checked_path(image)?)?;
                    *workspace = None;
                }
                #[cfg(not(target_os = "linux"))]
                {
                    return Err("EFS is managed by your Windows account; no container needs to be detached.".into());
                }
            }
            Action::CreateDefaultWorkspace => {
                #[cfg(windows)]
                {
                    let base = std::env::var_os("LOCALAPPDATA")
                        .ok_or("Cannot locate your local application folder.")?;
                    let parent = PathBuf::from(base).join("RepoStealer");
                    std::fs::create_dir_all(&parent)?;
                    let directory = parent.join("GitWorkspace");
                    let verified = if directory.exists() {
                        Workspace::open(&directory)?
                    } else {
                        Workspace::init(&directory)?
                    };
                    *workspace = Some(WorkspaceStatus {
                        path: verified.root().to_string_lossy().into(),
                        encryption: format!("{:?}", verified.encryption()),
                        container: None,
                    });
                }
                #[cfg(not(windows))]
                {
                    return Err("Choose the protected-container option on Linux.".into());
                }
            }
            Action::CaptureLocal {
                name,
                source,
                include_lfs,
            } => {
                let options = &Options {
                    include_lfs,
                    ..options.clone()
                };
                let root = Workspace::open(Path::new(
                    &workspace.as_ref().ok_or("workspace required")?.path,
                ))?;
                capture(
                    vault.as_mut().ok_or("vault required")?,
                    &name,
                    &checked_path(&source)?,
                    &root,
                    options,
                )?;
            }
            Action::CaptureSsh {
                name,
                url,
                private_key,
                host_key,
            } => {
                let url = repo_stealer_git::SshUrl::parse(&url)?;
                let identity = repo_stealer_git::SshIdentity {
                    private_key: private_key.as_deref().map(checked_path).transpose()?,
                    host_key,
                };
                let root = Workspace::open(Path::new(
                    &workspace.as_ref().ok_or("workspace required")?.path,
                ))?;
                return Ok(Outcome::Capture(capture_ssh(
                    vault.as_mut().ok_or("vault required")?,
                    &name,
                    &url,
                    &identity,
                    &root,
                    options,
                )?));
            }
            Action::CaptureRemote {
                name,
                url,
                username,
                token,
                ca_file,
                include_lfs,
            } => {
                let options = &Options {
                    include_lfs,
                    ..options.clone()
                };
                let url = RemoteUrl::parse(&url)?;
                let credentials = match (username, token) {
                    (None, None) => None,
                    (Some(username), Some(token)) => Some(Credentials {
                        username,
                        token: secret(token)?,
                    }),
                    _ => {
                        return Err(
                            "Supply both a username and token, or choose anonymous capture.".into(),
                        )
                    }
                };
                let ca_file = ca_file.as_deref().map(checked_path).transpose()?;
                let root = Workspace::open(Path::new(
                    &workspace.as_ref().ok_or("workspace required")?.path,
                ))?;
                return Ok(Outcome::Capture(capture_remote(
                    vault.as_mut().ok_or("vault required")?,
                    &name,
                    &url,
                    credentials,
                    ca_file.as_deref(),
                    &root,
                    options,
                )?));
            }
            Action::PreparePlan {
                name,
                verify_ancestry,
                provider,
                instance,
                repository,
                token,
                username,
                ca_file,
            } => {
                let destination = repo_stealer_migration::Destination::new(
                    provider,
                    instance.as_deref(),
                    &repository,
                )?;
                let access = token
                    .map(|token| {
                        secret(token).map(|token| repo_stealer_migration::Access {
                            token,
                            git_username: username,
                        })
                    })
                    .transpose()?;
                let ca = ca_file.as_deref().map(checked_path).transpose()?;
                let root = Workspace::open(Path::new(
                    &workspace.as_ref().ok_or("workspace required")?.path,
                ))?;
                return Ok(Outcome::Plan(Box::new((if verify_ancestry {
                    repo_stealer_migration::prepare_ancestry
                } else {
                    repo_stealer_migration::prepare
                })(
                    vault.as_ref().ok_or("vault required")?,
                    &name,
                    &destination,
                    access,
                    ca.as_deref(),
                    &root,
                    options,
                )?)));
            }
            Action::PrepareNewMigration {
                name,
                provider,
                instance,
                repository,
                token,
                username,
                ca_file,
            } => {
                let destination = repo_stealer_migration::Destination::new(
                    provider,
                    instance.as_deref(),
                    &repository,
                )?;
                let access = repo_stealer_migration::Access {
                    token: secret(token)?,
                    git_username: username,
                };
                let ca = ca_file.as_deref().map(checked_path).transpose()?;
                return Ok(Outcome::NewMigration(Box::new(
                    repo_stealer_migration::prepare_new(
                        vault.as_mut().ok_or("vault required")?,
                        &name,
                        &destination,
                        access,
                        ca.as_deref(),
                        options,
                    )?,
                )));
            }
            Action::ExecuteNewMigration {
                plan_id,
                confirmation,
                token,
                username,
                ca_file,
            } => {
                let access = repo_stealer_migration::Access {
                    token: secret(token)?,
                    git_username: username,
                };
                let ca = ca_file.as_deref().map(checked_path).transpose()?;
                let root = Workspace::open(Path::new(
                    &workspace.as_ref().ok_or("workspace required")?.path,
                ))?;
                return Ok(Outcome::Migration(repo_stealer_migration::execute_new(
                    vault.as_mut().ok_or("vault required")?,
                    &plan_id,
                    &confirmation,
                    access,
                    ca.as_deref(),
                    &root,
                    options,
                )?));
            }
            Action::InspectMigration { plan_id } => {
                return Ok(Outcome::History(Box::new(repo_stealer_migration::inspect(
                    vault.as_ref().ok_or("vault required")?,
                    &plan_id,
                )?)));
            }
            Action::ReconcileMigration {
                plan_id,
                token,
                username,
                ca_file,
            } => {
                let access = repo_stealer_migration::Access {
                    token: secret(token)?,
                    git_username: username,
                };
                let ca = ca_file.as_deref().map(checked_path).transpose()?;
                let root = Workspace::open(Path::new(
                    &workspace.as_ref().ok_or("workspace required")?.path,
                ))?;
                return Ok(Outcome::History(Box::new(
                    repo_stealer_migration::reconcile(
                        vault.as_mut().ok_or("vault required")?,
                        &plan_id,
                        access,
                        ca.as_deref(),
                        &root,
                        options,
                    )?,
                )));
            }
            Action::RestoreGit { name, destination } => {
                let root = Workspace::open(Path::new(
                    &workspace.as_ref().ok_or("workspace required")?.path,
                ))?;
                restore(
                    vault.as_ref().ok_or("vault required")?,
                    &name,
                    &checked_path(&destination)?,
                    &root,
                    options,
                )?;
            }
            Action::CreateBackup { destination } => {
                vault
                    .as_ref()
                    .ok_or("vault required")?
                    .backup(&checked_path(&destination)?)?;
            }
            Action::VerifyBackup { path, passphrase } => {
                Vault::verify_backup(&checked_path(&path)?, secret(passphrase)?)?;
            }
            Action::RestoreBackup {
                path: input,
                destination,
                passphrase,
            } => {
                let password = secret(passphrase)?;
                Vault::restore(
                    &checked_path(&input)?,
                    &checked_path(&destination)?,
                    password.clone(),
                )?;
                *vault = Some(Vault::open(&checked_path(&destination)?, password)?);
                *path = Some(destination);
            }
        }
        Ok(Outcome::Done)
    };
    result().map_err(|e| e.to_string())
}

fn secret(value: Passphrase) -> Result<SecretString, String> {
    let mut value = value.0;
    if value.is_empty() || value.len() > 4096 {
        return Err("Enter a passphrase of at most 4096 bytes.".into());
    }
    // Do not derive Debug/Serialize for actions or retain them in job history.
    Ok(SecretString::from(std::mem::take(&mut *value)))
}
fn checked_path(value: &str) -> Result<PathBuf, String> {
    if value.is_empty() || value.len() > 32768 || value.chars().any(char::is_control) {
        return Err("Choose a valid local path.".into());
    }
    Ok(PathBuf::from(value))
}
fn summarize(vault: &Vault, path: &str) -> VaultStatus {
    VaultStatus {
        path: path.into(),
        total_bytes: vault.entries().iter().map(|e| e.size).sum(),
        item_count: vault.entries().len(),
        record_index_saved: vault.record_index_saved(),
    }
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    fn finish(engine: &Engine) -> Status {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while std::time::Instant::now() < deadline {
            let status = engine.status().unwrap();
            if !status.busy {
                return status;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("background job did not finish");
    }
    #[test]
    fn queue_controls_reject_stale_jobs_without_cancelling_the_active_job() {
        let engine = Engine::new();
        let flag = Arc::new(AtomicBool::new(false));
        {
            let mut inner = engine.inner.lock().unwrap();
            inner.busy = true;
            inner.cancelled = Some(flag.clone());
            inner.queue_control = Some(Arc::new(repo_stealer_workflows::Control::default()));
            inner.jobs.push(Job {
                id: 9,
                label: "Run durable refresh queue".into(),
                state: "running".into(),
                phase: "Capturing".into(),
                started_at: 0,
                finished_at: None,
                error: None,
                cancellable: true,
                result: None,
            });
        }
        assert!(engine.cancel_owned(Some(8)).is_err());
        assert!(engine.pause_queue(8).is_err());
        assert!(!flag.load(Ordering::Relaxed));
        assert!(engine.pause_queue(9).is_ok());
        assert!(!flag.load(Ordering::Relaxed));
        assert!(engine.cancel_owned(Some(9)).is_ok());
        assert!(flag.load(Ordering::Relaxed));
        flag.store(false, Ordering::Relaxed);
        engine.inner.lock().unwrap().jobs[0].id = 10;
        assert!(engine.cancel_owned(Some(9)).is_err());
        assert!(!flag.load(Ordering::Relaxed));
    }
    #[test]
    fn locked_operations_are_gated_and_passwords_are_not_status_data() {
        let engine = Arc::new(Engine::new());
        assert!(engine.migration_history(0, 20).is_err());
        assert!(engine
            .start(Action::CreateBackup {
                destination: "out".into()
            })
            .is_err());
        assert!(engine
            .start(Action::CaptureLocal {
                name: "test".into(),
                source: "source".into(),
                include_lfs: false
            })
            .is_err());
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("vault").to_str().unwrap().to_owned();
        engine
            .start(Action::CreateVault {
                path: path.clone(),
                passphrase: "synthetic desktop passphrase".into(),
            })
            .unwrap();
        let status = finish(&engine);
        assert_eq!(status.jobs[0].state, "completed");
        assert!(status.vault.is_some());
        let before = status.jobs.len();
        assert!(engine
            .start_in_vault(Action::InspectRecordTypes, "another-vault")
            .is_err());
        assert_eq!(engine.status().unwrap().jobs.len(), before);
        engine
            .start_in_vault(Action::InspectRecordTypes, &path)
            .unwrap();
        assert_eq!(finish(&engine).jobs[0].state, "completed");
        // Saving metadata completes its job even though execution stays paused.
        engine
            .start_in_vault(
                Action::Workflow {
                    request: repo_stealer_workflows::Request::CreateQueue {
                        label: "Saved without starting".into(),
                        items: vec![repo_stealer_workflows::Draft {
                            name: "future-snapshot".into(),
                            source: repo_stealer_workflows::Source {
                                mode: repo_stealer_workflows::Mode::Local,
                                location: "opaque source reference".into(),
                            },
                            include_lfs: false,
                            profile: None,
                            previous_attempt: None,
                        }],
                        retry_of: None,
                    },
                },
                &path,
            )
            .unwrap();
        let saved = finish(&engine);
        assert_eq!(saved.jobs[0].state, "completed");
        let repo_stealer_workflows::Data::RefreshQueue(queue) = saved.workflow.unwrap().record.data
        else {
            panic!("missing saved queue");
        };
        assert_eq!(queue.state, repo_stealer_workflows::QueueState::Paused);
        assert!(queue
            .items
            .iter()
            .all(|item| item.state == repo_stealer_workflows::ItemState::Pending));
        assert!(saved.workspace.is_none());
        assert!(engine
            .start(Action::UnlockVault {
                path: path.clone(),
                passphrase: "ignored".into()
            })
            .is_err());
        engine.lock().unwrap();
        assert!(engine.status().unwrap().vault.is_none());
        assert!(engine.migration_history(0, 20).is_err());
        engine
            .start(Action::UnlockVault {
                path,
                passphrase: "wrong password".into(),
            })
            .unwrap();
        let status = finish(&engine);
        assert_eq!(status.jobs[0].state, "failed");
        assert!(status.vault.is_none());
        assert!(!status.jobs[0]
            .error
            .as_ref()
            .unwrap()
            .contains("wrong password"));
        assert!(engine.cancel().is_err());
    }
}
