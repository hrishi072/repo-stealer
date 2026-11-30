use std::{ffi::OsString, path::Path, sync::atomic::Ordering};
pub const HELP:&str="Local readiness: repo-stealer readiness [--work-root PATH]\nExplicit metadata-only Git/OpenSSH/agent and OS encryption/free-space checks.\nNo network, credential storage, service configuration or repository capture.\nJSON is advisory; Git operations recheck requirements. Exit 1 means capture is\nnot ready; SSH warnings can coexist with local/HTTPS readiness.";
pub fn run(args: &[OsString]) -> Result<(), String> {
    let workspace = match args {
        [] => None,
        [flag, path] if flag == "--work-root" => Some(Path::new(path)),
        _ => return Err(HELP.into()),
    };
    let options = repo_stealer_git::Options::default();
    let cancelled = options.cancelled.clone();
    ctrlc::set_handler(move || cancelled.store(true, Ordering::Relaxed))
        .map_err(|_| "Cannot install cancellation handler")?;
    let report = repo_stealer_git::readiness(workspace, &options)
        .map_err(|_| "Readiness stopped or unavailable")?;
    println!(
        "{}",
        serde_json::to_string(&report).map_err(|_| "Cannot encode readiness report")?
    );
    if report.capture_ready {
        Ok(())
    } else {
        Err("Capture is not ready. Review the diagnostics.".into())
    }
}
