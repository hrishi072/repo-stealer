use repo_stealer_vault::Vault;
use repo_stealer_workflows::{Request, Secret};
use serde::Deserialize;
use std::{
    ffi::OsString,
    io::{self, Read},
    path::Path,
    sync::atomic::Ordering,
};
pub const HELP: &str = "Encrypted workflow commands:
  repo-stealer workflows list VAULT [OFFSET] [--password-stdin]
  repo-stealer workflows inspect VAULT QUEUE_ID [--password-stdin]
  repo-stealer workflows apply VAULT --secrets-stdin [--work-root ROOT]

apply reads bounded JSON {\"vault_passphrase\":\"...\",\"request\":{\"kind\":...}}
from stdin. Requests: save_profile, remove_profile, create_queue, run_queue, discover.
Discover reads one profile-bound page with a fresh token, without Git activity.
Tokens/key paths/CA paths/SSH host trust belong only in run_queue inputs.
Profiles and queue records stay encrypted and travel in same-key backups.
list/inspect explicitly print decrypted metadata. No restored queue auto-runs.
run_queue requires a verified encrypted --work-root. Ctrl-C stops scheduling,
cancels the active capture and saves results where storage permits. Completed
snapshots are never replayed automatically; ambiguous attempts require requeue.";
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    vault_passphrase: Secret,
    request: Request,
}
pub fn run(args: &[OsString]) -> Result<(), String> {
    execute(args).map_err(|e| format!("{e:#}"))
}
fn execute(args: &[OsString]) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut positional = Vec::new();
    let mut password_stdin = false;
    let mut secrets_stdin = false;
    let mut work = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--password-stdin" {
            if password_stdin {
                return Err(HELP.into());
            }
            password_stdin = true;
        } else if arg == "--secrets-stdin" {
            if secrets_stdin {
                return Err(HELP.into());
            }
            secrets_stdin = true;
        } else if arg == "--work-root" {
            if work.is_some() {
                return Err(HELP.into());
            }
            work = Some(iter.next().ok_or(HELP)?);
        } else {
            positional.push(arg);
        }
    }
    if positional.len() < 2 || password_stdin && secrets_stdin {
        return Err(HELP.into());
    }
    let command = positional[0].to_str().ok_or(HELP)?;
    let path = Path::new(positional[1]);
    if command == "apply" {
        if positional.len() != 2 || !secrets_stdin {
            return Err(HELP.into());
        }
        let mut bytes = zeroize::Zeroizing::new(Vec::new());
        io::stdin()
            .take(4 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() > 4 * 1024 * 1024 {
            return Err("Workflow request exceeds 4 MiB".into());
        }
        let input: Envelope =
            serde_json::from_slice(&bytes).map_err(|_| "Invalid workflow request JSON")?;
        let mut vault = Vault::open(path, input.vault_passphrase.into_password()?)?;
        if input.request.running() != work.is_some() {
            return Err("Supply --work-root only for run_queue".into());
        }
        let view = match input.request {
            Request::Discover {
                profile,
                page,
                token,
                ca_file,
            } => {
                let options = repo_stealer_git::Options::default();
                let cancelled = options.cancelled.clone();
                ctrlc::set_handler(move || cancelled.store(true, Ordering::Relaxed))?;
                let result = repo_stealer_workflows::discover(
                    &vault, profile, page, token, ca_file, &options,
                )?;
                println!("{}", serde_json::to_string(&result)?);
                if result.result.issue.is_some() {
                    return Err(
                        "Discovery incomplete; review the issue and retry explicitly".into(),
                    );
                }
                return Ok(());
            }
            Request::SaveProfile {
                id,
                expected_revision,
                label,
                provider,
                instance,
            } => repo_stealer_workflows::save_profile(
                &mut vault,
                id.as_deref(),
                expected_revision,
                label,
                provider,
                instance.as_deref(),
            )?,
            Request::RemoveProfile {
                id,
                expected_revision,
            } => repo_stealer_workflows::remove_profile(&mut vault, &id, expected_revision)?,
            Request::CreateQueue {
                label,
                items,
                retry_of,
            } => repo_stealer_workflows::create_queue(&mut vault, label, items, retry_of)?,
            Request::RunQueue { reference, inputs } => {
                let workspace = repo_stealer_git::Workspace::open(Path::new(work.unwrap()))?;
                let options = repo_stealer_git::Options::default();
                let cancelled = options.cancelled.clone();
                ctrlc::set_handler(move || cancelled.store(true, Ordering::Relaxed))?;
                repo_stealer_workflows::run(
                    &mut vault,
                    &reference,
                    inputs,
                    &workspace,
                    &options,
                    &repo_stealer_workflows::Control::default(),
                    &|_| {},
                )?
            }
        };
        println!("{}", serde_json::to_string(&view)?);
        if let repo_stealer_workflows::Data::RefreshQueue(queue) = &view.record.data {
            if queue.state != repo_stealer_workflows::QueueState::Completed
                && command == "apply"
                && work.is_some()
            {
                return Err("Queue stopped or needs review. Inspect its encrypted results.".into());
            }
        }
    } else {
        if secrets_stdin || work.is_some() {
            return Err(HELP.into());
        }
        let vault = Vault::open(path, crate::vault::password(password_stdin, false)?)?;
        match command {
            "list" if positional.len() == 2 || positional.len() == 3 => {
                let offset = positional
                    .get(2)
                    .map(|v| v.to_str().ok_or(HELP)?.parse::<usize>().map_err(|_| HELP))
                    .transpose()?
                    .unwrap_or(0);
                println!(
                    "{}",
                    serde_json::to_string(&repo_stealer_workflows::list(&vault, offset, 20)?)?
                );
            }
            "inspect" if positional.len() == 3 => println!(
                "{}",
                serde_json::to_string(&repo_stealer_workflows::get_queue(
                    &vault,
                    positional[2].to_str().ok_or(HELP)?
                )?)?
            ),
            _ => return Err(HELP.into()),
        }
    }
    Ok(())
}
