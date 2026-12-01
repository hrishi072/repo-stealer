use super::*;

/// Expensive, opt-in graph preview. No source/destination/vault writes.
pub fn prepare_ancestry(
    vault: &Vault,
    name: &str,
    destination: &Destination,
    access: Option<Access>,
    ca: Option<&Path>,
    workspace: &Workspace,
    options: &Options,
) -> Result<Plan> {
    // Fully restore/authenticate the source before any provider/network call.
    let graph = repo_stealer_git::VerifiedAncestry::open(vault, name, workspace, options)?;
    let mut plan = prepare_source(
        graph.source_snapshot().clone(),
        destination,
        access.clone(),
        ca,
        workspace,
        options,
    )?;
    plan.summary.source_verification = "verified_git_object_graph".into();
    let Some(expected) = plan.observed.as_ref() else {
        return Ok(plan);
    };
    let repo = plan
        .summary
        .repository
        .as_ref()
        .expect("Observed destination has an identity")
        .clone();
    let username = access
        .as_ref()
        .and_then(|a| a.git_username.clone())
        .or_else(|| plan.summary.actor.as_ref().map(|a| a.login.clone()))
        .unwrap_or_else(|| {
            match destination.provider {
                Provider::Github => "x-access-token",
                Provider::Gitlab => "oauth2",
            }
            .into()
        });
    let changes = graph.compare_remote(
        &RemoteUrl::parse(&repo.clone_url)?,
        access.as_ref().map(|a| Credentials {
            username: username.clone(),
            token: a.token.clone(),
        }),
        ca,
        expected,
    );
    check(options)?;
    match changes {
        Ok(changes) => {
            let api = http::Api::new(access.as_ref(), ca, options)?;
            let after = repository(&api, destination, &mut plan.summary);
            let actor_after = if access.is_some() {
                actor(&api, destination, &mut plan.summary)
            } else {
                None
            };
            check(options)?;
            let refs_after = observe_remote(
                &RemoteUrl::parse(&repo.clone_url)?,
                access.as_ref().map(|a| Credentials {
                    username: username.clone(),
                    token: a.token.clone(),
                }),
                ca,
                workspace,
                options,
            );
            check(options)?;
            if after.as_ref() != Some(&repo)
                || actor_after != plan.summary.actor
                || refs_after.as_ref().ok() != Some(expected)
            {
                plan.summary.blockers.push(
                    "destination_identity_permissions_or_refs_changed_during_ancestry".into(),
                );
                plan.rows.clear();
            } else {
                for row in &mut plan.rows {
                    row.change = changes
                        .get(&row.name)
                        .ok_or_else(|| anyhow::anyhow!("Ancestry rows differ from preview"))?
                        .clone();
                }
                plan.summary
                    .warnings
                    .retain(|w| w != "ancestry_and_git_object_graph_not_verified_by_this_preview");
                plan.summary.warnings.push(
                    "verified_git_ancestry_is_not_write_authorization_or_lfs_payload_verification"
                        .into(),
                );
            }
        }
        Err(_) => {
            plan.rows.clear();
            plan.summary
                .blockers
                .push("ancestry_graph_unavailable_incompatible_or_destination_changed".into());
        }
    }
    plan.summary.rows = plan.rows.len();
    plan.summary.counts.clear();
    for row in &plan.rows {
        *plan.summary.counts.entry(row.change.clone()).or_default() += 1;
    }
    refuse_reflection(&plan, access.as_ref())?;
    Ok(plan)
}
