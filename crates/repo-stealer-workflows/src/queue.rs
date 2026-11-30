use super::*;
use repo_stealer_git::{Credentials, Options, SshIdentity, Workspace};
use repo_stealer_vault::Vault;
use std::{
    collections::BTreeSet,
    sync::{atomic::Ordering, Mutex},
};
/// The mutex linearizes pause acknowledgement against claiming the next item.
#[derive(Default)]
pub struct Control {
    paused: Mutex<bool>,
}
impl Control {
    pub fn pause(&self) -> Result<()> {
        *self
            .paused
            .lock()
            .map_err(|_| anyhow::anyhow!("Queue control unavailable"))? = true;
        Ok(())
    }
    fn claim(&self) -> Result<bool> {
        Ok(!*self
            .paused
            .lock()
            .map_err(|_| anyhow::anyhow!("Queue control unavailable"))?)
    }
}
fn validate_input(input: &RunInput) -> Result<()> {
    validate_draft(&input.reviewed)?;
    if let Some(token) = &input.token {
        ensure!(
            !token.0.is_empty() && token.0.len() <= 4096 && !token.0.chars().any(char::is_control),
            "Invalid source credential"
        );
    }
    if let Some(username) = &input.username {
        ensure!(
            !username.is_empty()
                && !username.contains(':')
                && username.len() <= 1024
                && !username.chars().any(char::is_control),
            "Invalid source username"
        );
    }
    if let Some(ca) = &input.ca_file {
        path(ca)?;
    }
    if let Some(key) = &input.private_key {
        path(key)?;
    }
    match input.reviewed.source.mode {
        Mode::Local => {
            path(&input.reviewed.source.location)?;
            ensure!(
                input.username.is_none()
                    && input.token.is_none()
                    && input.ca_file.is_none()
                    && input.private_key.is_none()
                    && input.host_key.is_none()
                    && !input.host_confirmed,
                "Local capture must not carry remote credentials"
            );
        }
        Mode::Https => {
            ensure!(
                input.username.is_some() == input.token.is_some()
                    && input.private_key.is_none()
                    && input.host_key.is_none()
                    && !input.host_confirmed,
                "Review HTTPS credentials separately from SSH"
            );
        }
        Mode::Ssh => {
            ensure!(
                input.username.is_none()
                    && input.token.is_none()
                    && input.ca_file.is_none()
                    && input.host_confirmed,
                "Review the SSH fingerprint for this attempt"
            );
            input
                .host_key
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("SSH host key required"))?
                .validate()?;
        }
    }
    Ok(())
}
fn capture(
    vault: &mut Vault,
    input: RunInput,
    workspace: &Workspace,
    options: &Options,
) -> Result<()> {
    let options = &Options {
        include_lfs: input.reviewed.include_lfs,
        ..options.clone()
    };
    let source = &input.reviewed.source.location;
    let name = &input.reviewed.name;
    match input.reviewed.source.mode {
        Mode::Local => {
            repo_stealer_git::capture(vault, name, Path::new(source), workspace, options)?
        }
        Mode::Https => {
            let credentials = match (input.username, input.token) {
                (Some(username), Some(mut token)) => Some(Credentials {
                    username,
                    token: SecretString::from(std::mem::take(&mut *token.0)),
                }),
                (None, None) => None,
                _ => anyhow::bail!("Invalid HTTPS credentials"),
            };
            repo_stealer_git::capture_remote(
                vault,
                name,
                &RemoteUrl::parse(source)?,
                credentials,
                input.ca_file.as_deref().map(Path::new),
                workspace,
                options,
            )?;
        }
        Mode::Ssh => {
            repo_stealer_git::capture_ssh(
                vault,
                name,
                &SshUrl::parse(source)?,
                &SshIdentity {
                    private_key: input.private_key.map(Into::into),
                    host_key: input
                        .host_key
                        .ok_or_else(|| anyhow::anyhow!("SSH host key required"))?,
                },
                workspace,
                options,
            )?;
        }
    }
    Ok(())
}
/// Each capture intent and result is committed before proceeding. No retry or
/// adoption by name. An ambiguous publication remains an interrupted attempt.
pub fn run(
    vault: &mut Vault,
    reference: &Reference,
    inputs: Vec<RunInput>,
    workspace: &Workspace,
    options: &Options,
    control: &Control,
    changed: &dyn Fn(&View),
) -> Result<View> {
    run_using(
        vault,
        reference,
        inputs,
        options,
        control,
        changed,
        |vault, input, options| capture(vault, input, workspace, options),
    )
}
pub(crate) fn run_using(
    vault: &mut Vault,
    reference: &Reference,
    inputs: Vec<RunInput>,
    options: &Options,
    control: &Control,
    changed: &dyn Fn(&View),
    mut capture: impl FnMut(&mut Vault, RunInput, &Options) -> Result<()>,
) -> Result<View> {
    let mut current = records::raw_queue(vault, &reference.id)?;
    ensure!(
        current.reference == *reference,
        "Queue changed; reload and review it"
    );
    let Data::RefreshQueue(mut queue) = current.record.data.clone() else {
        unreachable!()
    };
    ensure!(
        queue.state != QueueState::Running
            && queue.state != QueueState::Completed
            && !queue.items.iter().any(|i| i.state == ItemState::Running),
        "Interrupted or completed attempts cannot be replayed; create a reviewed requeue"
    );
    let pending: Vec<_> = queue
        .items
        .iter()
        .filter(|i| i.state == ItemState::Pending)
        .collect();
    ensure!(
        !pending.is_empty() && pending.len() == inputs.len(),
        "Review every pending item with fresh credentials"
    );
    let mut seen = BTreeSet::new();
    for input in &inputs {
        validate_input(input)?;
        ensure!(seen.insert(&input.attempt_id)&&pending.iter().any(|item|item.attempt_id==input.attempt_id&&item.draft==input.reviewed),"Reviewed source changed; reload the queue");
        records::profile_binding(vault, &input.reviewed)?;
        ensure!(
            !vault
                .entries()
                .iter()
                .any(|e| e.name == input.reviewed.name),
            "Snapshot name exists; inspect it and create a new reviewed attempt"
        );
    }
    // Stopping before any intent leaves the original paused record untouched.
    if options.cancelled.load(Ordering::Relaxed) || !control.claim()? {
        return Ok(current);
    }
    queue.state = QueueState::Running;
    current = records::save(
        vault,
        Some(&current.reference),
        Data::RefreshQueue(queue.clone()),
    )?;
    changed(&current);
    let mut inputs = inputs
        .into_iter()
        .map(|input| (input.attempt_id.clone(), input))
        .collect::<std::collections::BTreeMap<_, _>>();
    for index in 0..queue.items.len() {
        if queue.items[index].state != ItemState::Pending {
            continue;
        }
        if options.cancelled.load(Ordering::Relaxed) || !control.claim()? {
            break;
        }
        queue.items[index].state = ItemState::Running;
        options.report("Persisting encrypted capture intent");
        current = records::save(
            vault,
            Some(&current.reference),
            Data::RefreshQueue(queue.clone()),
        )?;
        changed(&current);
        let input = inputs.remove(&queue.items[index].attempt_id).unwrap();
        let result = if options.cancelled.load(Ordering::Relaxed) {
            Err(anyhow::anyhow!("Queue stopped"))
        } else {
            capture(vault, input, options)
        };
        let item = &mut queue.items[index];
        match result {
            Ok(()) => {
                let entry = vault
                    .entries()
                    .iter()
                    .find(|e| e.name == item.draft.name)
                    .ok_or_else(|| {
                        anyhow::anyhow!("Capture outcome unavailable; inspect the archive")
                    })?;
                item.snapshot = Some(Evidence {
                    id: entry.id.clone(),
                    name: entry.name.clone(),
                    sha256: entry.sha256.clone(),
                    size: entry.size,
                });
                item.state = ItemState::Captured;
            }
            Err(_) => {
                if vault.entries().iter().any(|e| e.name == item.draft.name) {
                    item.state = ItemState::NeedsReview;
                    item.failure = Some("capture_outcome_unknown".into());
                } else if options.cancelled.load(Ordering::Relaxed) {
                    item.state = ItemState::Cancelled;
                    item.failure = Some("capture_cancelled".into());
                } else {
                    item.state = ItemState::Failed;
                    item.failure = Some("capture_failed".into());
                }
                queue.state = if options.cancelled.load(Ordering::Relaxed) {
                    QueueState::Stopped
                } else {
                    QueueState::Failed
                };
            }
        }
        options.report("Saving encrypted capture result");
        current = records::save(
            vault,
            Some(&current.reference),
            Data::RefreshQueue(queue.clone()),
        )?;
        changed(&current);
        if queue.state != QueueState::Running {
            break;
        }
    }
    queue.state = if options.cancelled.load(Ordering::Relaxed) {
        QueueState::Stopped
    } else if queue.items.iter().all(|i| i.state == ItemState::Captured) {
        QueueState::Completed
    } else if queue.items.iter().any(|i| {
        matches!(
            i.state,
            ItemState::Failed | ItemState::NeedsReview | ItemState::Cancelled
        )
    }) {
        QueueState::NeedsReview
    } else {
        QueueState::Paused
    };
    current = records::save(vault, Some(&current.reference), Data::RefreshQueue(queue))?;
    changed(&current);
    Ok(current)
}
