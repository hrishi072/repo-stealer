//! Read-only graph analysis in owned, verified encrypted temporary storage.
use crate::{
    remote::{advertised, configure_https},
    repository::inspect_source,
    runner::Runner,
    Advertisement, Credentials, Options, RemoteUrl, Workspace,
};
use anyhow::{ensure, Result};
use repo_stealer_vault::Vault;
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsStr,
    fs,
    path::Path,
};

const MAX_REFS: usize = 512;
fn portable(name: &str) -> bool {
    name.starts_with("refs/heads/") || name.starts_with("refs/tags/")
}
fn selected(refs: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    refs.iter()
        .filter(|(n, _)| portable(n))
        .map(|(n, o)| (n.clone(), o.clone()))
        .collect()
}

/// This type exposes reads only. It has no push, API mutation or vault writer.
pub struct VerifiedAncestry {
    session: tempfile::TempDir,
    workspace: Workspace,
    source_refs: BTreeMap<String, String>,
    format: String,
    snapshot: crate::SnapshotRefs,
    options: Options,
}
impl VerifiedAncestry {
    pub fn open(
        vault: &Vault,
        name: &str,
        workspace: &Workspace,
        options: &Options,
    ) -> Result<Self> {
        options.check()?;
        let snapshot = crate::snapshot_refs(vault, name, options)?;
        let source_refs = selected(&snapshot.refs);
        ensure!(
            source_refs.len() <= MAX_REFS,
            "Ancestry analysis supports at most 512 branch/tag refs"
        );
        let session = workspace.session()?;
        let nested = Workspace::open(session.path())?;
        let source = session.path().join("source.git");
        options.report("Restoring and verifying source history offline for ancestry");
        crate::restore(vault, name, &source, &nested, options)?;
        Ok(Self {
            session,
            workspace: nested,
            source_refs,
            format: snapshot.object_format.clone(),
            snapshot,
            options: options.clone(),
        })
    }
    pub fn source_snapshot(&self) -> &crate::SnapshotRefs {
        &self.snapshot
    }

    pub fn compare_remote(
        &self,
        url: &RemoteUrl,
        credentials: Option<Credentials>,
        ca: Option<&Path>,
        expected: &Advertisement,
    ) -> Result<BTreeMap<String, String>> {
        self.options.check()?;
        let destination_refs = selected(&expected.refs);
        let names: BTreeSet<_> = self
            .source_refs
            .keys()
            .chain(destination_refs.keys())
            .collect();
        ensure!(
            names.len() <= MAX_REFS,
            "Ancestry analysis supports at most 512 combined branch/tag refs"
        );
        let root = self.session.path().join("analysis");
        fs::create_dir(&root)?;
        let mut runner = Runner::new(&root, &self.options)?;
        runner.check_version()?;
        configure_https(&root, url, credentials, ca)?;
        self.workspace.verify_tree(self.session.path())?;
        runner.enable_https();
        ensure!(
            &advertised(&runner, url)? == expected,
            "Destination changed before ancestry acquisition"
        );
        let destination = self.session.path().join("destination.git");
        self.options
            .report("Reading full destination Git history for ancestry (no remote writes)");
        runner.run(
            None,
            &[
                OsStr::new("clone"),
                OsStr::new("--mirror"),
                OsStr::new("--no-local"),
                OsStr::new("--no-hardlinks"),
                OsStr::new("--no-checkout"),
                OsStr::new("--ref-format=reftable"),
                OsStr::new("--"),
                OsStr::new(url.as_str()),
                destination.as_os_str(),
            ],
        )?;
        let manifest = inspect_source(&runner, &destination)?;
        expected.matches(&manifest)?;
        ensure!(
            runner.run(
                Some(&destination),
                &[OsStr::new("rev-parse"), OsStr::new("--show-object-format")]
            )? == format!("{}\n", self.format).as_bytes(),
            "Git object formats differ"
        );
        // An owned query-only repository combines two already verified stores.
        // Fixed relative paths are portable and cannot inject workspace paths.
        // Alternates are never accepted from an archive or remote repository.
        let graph = self.session.path().join("graph.git");
        runner.init(&graph, &self.format)?;
        fs::create_dir_all(graph.join("objects/info"))?;
        fs::write(
            graph.join("objects/info/alternates"),
            b"../../source.git/objects\n../../destination.git/objects\n",
        )?;
        self.workspace.verify_tree(self.session.path())?;
        self.options
            .report("Classifying verified branch ancestry and tag conflicts");
        let rows = classify(&runner, &graph, &self.source_refs, &destination_refs)?;
        ensure!(
            &advertised(&runner, url)? == expected,
            "Destination changed during ancestry analysis"
        );
        self.options.check()?;
        self.workspace.verify_tree(self.session.path())?;
        Ok(rows)
    }
}

fn classify(
    runner: &Runner,
    graph: &Path,
    source: &BTreeMap<String, String>,
    destination: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>> {
    let names: BTreeSet<_> = source.keys().chain(destination.keys()).collect();
    ensure!(names.len() <= MAX_REFS, "Ancestry ref limit exceeded");
    let mut result = BTreeMap::new();
    for name in names {
        let change = match (source.get(name), destination.get(name)) {
            (None, _) => "destination_only_preserve",
            (Some(a), Some(b)) if a == b => "unchanged",
            (Some(_), None) if name.starts_with("refs/tags/") => "create_candidate",
            (Some(_), Some(_)) if name.starts_with("refs/tags/") => "tag_conflict_preserve",
            (Some(a), b) => {
                let commit = |oid: &str| -> Result<bool> {
                    Ok(runner.run(
                        Some(graph),
                        &[OsStr::new("cat-file"), OsStr::new("-t"), OsStr::new(oid)],
                    )? == b"commit\n")
                };
                let a_commit = commit(a)?;
                let b_commit = match b {
                    Some(b) => commit(b)?,
                    None => true,
                };
                if !a_commit || !b_commit {
                    "unsupported_branch_object"
                } else if let Some(b) = b {
                    let ancestor = |old: &str, new: &str| {
                        runner.optional(
                            graph,
                            &[
                                OsStr::new("merge-base"),
                                OsStr::new("--is-ancestor"),
                                OsStr::new(old),
                                OsStr::new(new),
                            ],
                        )
                    };
                    if ancestor(b, a)?.is_some() {
                        "fast_forward_candidate"
                    } else if ancestor(a, b)?.is_some() {
                        "destination_ahead_preserve"
                    } else if runner
                        .optional(
                            graph,
                            &[OsStr::new("merge-base"), OsStr::new(a), OsStr::new(b)],
                        )?
                        .is_some()
                    {
                        "diverged_preserve"
                    } else {
                        "unrelated_preserve"
                    }
                } else {
                    "create_candidate"
                }
            }
        };
        result.insert(name.clone(), change.into());
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn commit(runner: &Runner, path: &Path, tree: &str, parents: &[&str], message: &str) -> String {
        let mut args = vec![
            OsStr::new("-c"),
            OsStr::new("user.name=Fixture"),
            OsStr::new("-c"),
            OsStr::new("user.email=fixture@example.invalid"),
            OsStr::new("commit-tree"),
            OsStr::new(tree),
        ];
        for parent in parents {
            args.extend([OsStr::new("-p"), OsStr::new(parent)]);
        }
        args.extend([OsStr::new("-m"), OsStr::new(message)]);
        String::from_utf8(runner.run(Some(path), &args).unwrap())
            .unwrap()
            .trim()
            .into()
    }
    #[test]
    fn real_graphs_classify_both_formats_without_rewriting_refs() {
        for format in ["sha1", "sha256"] {
            let root = tempfile::tempdir().unwrap();
            let config = root.path().join("runner");
            fs::create_dir(&config).unwrap();
            let options = Options::default();
            let runner = Runner::new(&config, &options).unwrap();
            let source = root.path().join("source.git");
            let dest = root.path().join("destination.git");
            let graph = root.path().join("graph.git");
            for path in [&source, &dest, &graph] {
                runner.init(path, format).unwrap();
            }
            let tree =
                String::from_utf8(runner.run(Some(&source), &[OsStr::new("mktree")]).unwrap())
                    .unwrap()
                    .trim()
                    .to_owned();
            let dest_tree =
                String::from_utf8(runner.run(Some(&dest), &[OsStr::new("mktree")]).unwrap())
                    .unwrap()
                    .trim()
                    .to_owned();
            let a = commit(&runner, &source, &tree, &[], "base");
            let b = commit(&runner, &source, &tree, &[&a], "left");
            let c = commit(&runner, &source, &tree, &[&a], "right");
            let unrelated = commit(&runner, &dest, &dest_tree, &[], "other root");
            let tag = |label: &str| {
                let input = root.path().join(format!("{label}.tag"));
                fs::write(&input,format!("object {a}\ntype commit\ntag v1\ntagger Fixture <fixture@example.invalid> 1000000000 +0000\n\n{label}\n")).unwrap();
                String::from_utf8(
                    runner
                        .run_input(Some(&source), &[OsStr::new("mktag")], Some(&input))
                        .unwrap(),
                )
                .unwrap()
                .trim()
                .to_owned()
            };
            let tag_a = tag("first");
            let tag_b = tag("second");
            fs::create_dir_all(graph.join("objects/info")).unwrap();
            fs::write(
                graph.join("objects/info/alternates"),
                b"../../source.git/objects\n../../destination.git/objects\n",
            )
            .unwrap();
            let source_refs: BTreeMap<_, _> = [
                ("refs/heads/fast", &b),
                ("refs/heads/ahead", &a),
                ("refs/heads/diverged", &b),
                ("refs/heads/unrelated", &b),
                ("refs/heads/same", &a),
                ("refs/heads/new", &b),
                ("refs/heads/not-commit", &tree),
                ("refs/tags/v1", &tag_a),
                ("refs/tags/new", &tag_a),
                ("refs/tags/same", &tag_a),
            ]
            .into_iter()
            .map(|(n, o)| (n.into(), o.clone()))
            .collect();
            let destination_refs: BTreeMap<_, _> = [
                ("refs/heads/fast", &a),
                ("refs/heads/ahead", &b),
                ("refs/heads/diverged", &c),
                ("refs/heads/unrelated", &unrelated),
                ("refs/heads/same", &a),
                ("refs/heads/dest-only", &unrelated),
                ("refs/heads/not-commit", &a),
                ("refs/tags/v1", &tag_b),
                ("refs/tags/same", &tag_a),
            ]
            .into_iter()
            .map(|(n, o)| (n.into(), o.clone()))
            .collect();
            let rows = classify(&runner, &graph, &source_refs, &destination_refs).unwrap();
            for (name, change) in [
                ("fast", "fast_forward_candidate"),
                ("ahead", "destination_ahead_preserve"),
                ("diverged", "diverged_preserve"),
                ("unrelated", "unrelated_preserve"),
                ("same", "unchanged"),
                ("new", "create_candidate"),
                ("dest-only", "destination_only_preserve"),
                ("not-commit", "unsupported_branch_object"),
            ] {
                assert_eq!(rows[&format!("refs/heads/{name}")], change);
            }
            assert_eq!(rows["refs/tags/v1"], "tag_conflict_preserve");
            assert_eq!(rows["refs/tags/new"], "create_candidate");
            assert_eq!(rows["refs/tags/same"], "unchanged");
            let missing = BTreeMap::from([("refs/heads/fast".into(), "f".repeat(a.len()))]);
            assert!(classify(&runner, &graph, &missing, &destination_refs).is_err());
            let excessive = (0..=MAX_REFS)
                .map(|i| (format!("refs/heads/{i}"), a.clone()))
                .collect();
            assert!(classify(&runner, &graph, &excessive, &BTreeMap::new()).is_err());
            options
                .cancelled
                .store(true, std::sync::atomic::Ordering::Relaxed);
            assert!(classify(&runner, &graph, &source_refs, &destination_refs).is_err());
            // Query repositories contain no refs; caller-provided observed maps
            // never cause local/remote ref updates or push commands.
            options
                .cancelled
                .store(false, std::sync::atomic::Ordering::Relaxed);
            for path in [&source, &dest, &graph] {
                assert!(runner
                    .run(Some(path), &[OsStr::new("for-each-ref")])
                    .unwrap()
                    .is_empty());
            }
        }
    }
}
