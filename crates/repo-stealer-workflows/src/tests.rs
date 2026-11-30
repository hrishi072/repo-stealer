use super::*;
use repo_stealer_git::Options;
use repo_stealer_vault::Vault;
use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    sync::atomic::Ordering,
};
fn password() -> SecretString {
    SecretString::from("synthetic workflow passphrase".to_owned())
}
fn draft(name: &str) -> Draft {
    Draft {
        name: name.into(),
        source: Source {
            mode: Mode::Local,
            location: std::env::temp_dir()
                .join("synthetic-source")
                .to_string_lossy()
                .into(),
        },
        include_lfs: false,
        profile: None,
        previous_attempt: None,
    }
}
fn items(view: &View) -> &Queue {
    let Data::RefreshQueue(q) = &view.record.data else {
        panic!()
    };
    q
}
fn inputs(view: &View) -> Vec<RunInput> {
    items(view)
        .items
        .iter()
        .filter(|i| i.state == ItemState::Pending)
        .map(|item| RunInput::local(item.attempt_id.clone(), item.draft.clone()))
        .collect()
}
fn capture(vault: &mut Vault, input: RunInput, _: &Options) -> Result<()> {
    vault.put_typed(
        &input.reviewed.name,
        RecordInfo::new(RecordKind::GitSnapshot),
        &b"synthetic capture evidence"[..],
    )
}
#[test]
fn profiles_are_versioned_scoped_removed_and_recoverable() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("vault");
    let mut vault = Vault::create(&root, password()).unwrap();
    let p = save_profile(
        &mut vault,
        None,
        None,
        "Synthetic personal host".into(),
        Provider::Gitlab,
        Some("https://example.invalid/platform"),
    )
    .unwrap();
    let Data::ConnectionProfile(Some(profile)) = &p.record.data else {
        panic!()
    };
    assert_eq!(profile.instance, "https://example.invalid/platform/");
    for url in [
        "http://example.invalid/",
        "https://user:token@example.invalid/",
        "https://example.invalid/api/v4",
        "https://example.invalid/p?q=token",
        "https://example.invalid/%2f",
    ] {
        assert!(save_profile(
            &mut vault,
            None,
            None,
            "invalid".into(),
            Provider::Github,
            Some(url)
        )
        .is_err());
    }
    let mut d = draft("future");
    d.source = Source {
        mode: Mode::Https,
        location: "https://example.invalid/platform/group/repository.git".into(),
    };
    d.profile = Some(p.reference.clone());
    assert!(records::profile_binding(&vault, &d).is_ok());
    for url in [
        "https://other.invalid/platform/repo.git",
        "https://example.invalid/platform-other/repo.git",
    ] {
        let mut bad = d.clone();
        bad.source.location = url.into();
        assert!(records::profile_binding(&vault, &bad).is_err());
    }
    let edited = save_profile(
        &mut vault,
        Some(&p.reference.id),
        Some(0),
        "Renamed".into(),
        Provider::Gitlab,
        Some("https://example.invalid/platform"),
    )
    .unwrap();
    assert!(records::profile_binding(&vault, &d).is_err());
    assert!(remove_profile(&mut vault, &p.reference.id, 0).is_err());
    assert_eq!(edited.reference.revision, 1);
    remove_profile(&mut vault, &p.reference.id, 1).unwrap();
    assert!(list(&vault, 0, 20).unwrap().profiles.is_empty());
    let backup = temp.path().join("same-key.rsbackup");
    vault.backup(&backup).unwrap();
    let recovered = temp.path().join("recovered");
    Vault::restore(&backup, &recovered, password()).unwrap();
    let recovered = Vault::open(&recovered, password()).unwrap();
    assert!(list(&recovered, 0, 20).unwrap().profiles.is_empty());
    for file in std::fs::read_dir(root.join("data/objects")).unwrap() {
        assert!(!std::fs::read(file.unwrap().path())
            .unwrap()
            .windows(b"Synthetic personal host".len())
            .any(|w| w == b"Synthetic personal host"));
    }
}
#[test]
fn pause_continuation_results_and_requeue_never_replay_success() {
    let temp = tempfile::tempdir().unwrap();
    let mut vault = Vault::create(&temp.path().join("vault"), password()).unwrap();
    let initial = create_queue(
        &mut vault,
        "Two captures".into(),
        vec![draft("first"), draft("second")],
        None,
    )
    .unwrap();
    let control = Control::default();
    let options = Options::default();
    let mut calls = 0;
    let paused = queue::run_using(
        &mut vault,
        &initial.reference,
        inputs(&initial),
        &options,
        &control,
        &|_| {},
        |v, i, o| {
            calls += 1;
            capture(v, i, o)?;
            control.pause()?;
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(calls, 1);
    assert_eq!(items(&paused).state, QueueState::Paused);
    assert_eq!(items(&paused).items[0].state, ItemState::Captured);
    assert_eq!(items(&paused).items[1].state, ItemState::Pending);
    let proof = items(&paused).items[0].snapshot.as_ref().unwrap();
    assert!(vault
        .entries()
        .iter()
        .any(|e| e.id == proof.id && e.sha256 == proof.sha256));
    assert!(queue::run_using(
        &mut vault,
        &initial.reference,
        vec![],
        &options,
        &Control::default(),
        &|_| {},
        capture
    )
    .is_err());
    let completed = queue::run_using(
        &mut vault,
        &paused.reference,
        inputs(&paused),
        &options,
        &Control::default(),
        &|_| {},
        capture,
    )
    .unwrap();
    assert_eq!(items(&completed).state, QueueState::Completed);
    assert!(queue::run_using(
        &mut vault,
        &completed.reference,
        vec![],
        &options,
        &Control::default(),
        &|_| {},
        capture
    )
    .is_err());
    let mut retry = draft("must-not-replay");
    retry.previous_attempt = Some(items(&completed).items[0].attempt_id.clone());
    assert!(create_queue(
        &mut vault,
        "Bad replay".into(),
        vec![retry],
        Some(completed.reference)
    )
    .is_err());
}
#[test]
fn crash_after_publication_remains_ambiguous_after_backup_and_recovery() {
    let temp = tempfile::tempdir().unwrap();
    let mut vault = Vault::create(&temp.path().join("vault"), password()).unwrap();
    let initial = create_queue(
        &mut vault,
        "Interrupt".into(),
        vec![draft("published"), draft("later")],
        None,
    )
    .unwrap();
    let crashed = catch_unwind(AssertUnwindSafe(|| {
        queue::run_using(
            &mut vault,
            &initial.reference,
            inputs(&initial),
            &Options::default(),
            &Control::default(),
            &|_| {},
            |v, i, o| {
                capture(v, i, o)?;
                panic!("synthetic crash between publication and result")
            },
        )
    }));
    assert!(crashed.is_err());
    let id = &initial.reference.id;
    let view = get_queue(&vault, id).unwrap();
    assert_eq!(items(&view).state, QueueState::Interrupted);
    assert_eq!(items(&view).items[0].state, ItemState::NeedsReview);
    assert!(items(&view).items[0].snapshot.is_none());
    assert!(vault.entries().iter().any(|e| e.name == "published"));
    let backup = temp.path().join("queue.rsbackup");
    vault.backup(&backup).unwrap();
    let recovered = temp.path().join("recovered");
    Vault::restore(&backup, &recovered, password()).unwrap();
    let mut vault = Vault::open(&recovered, password()).unwrap();
    let view = get_queue(&vault, id).unwrap();
    assert_eq!(items(&view).state, QueueState::Interrupted);
    assert!(queue::run_using(
        &mut vault,
        &view.reference,
        inputs(&view),
        &Options::default(),
        &Control::default(),
        &|_| {},
        capture
    )
    .is_err());
    let mut retry = draft("reviewed-new-name");
    retry.previous_attempt = Some(items(&view).items[0].attempt_id.clone());
    let retry = create_queue(
        &mut vault,
        "Reviewed retry".into(),
        vec![retry],
        Some(view.reference.clone()),
    )
    .unwrap();
    assert_ne!(
        items(&retry).items[0].attempt_id,
        items(&view).items[0].attempt_id
    );
}
#[test]
fn failures_stop_scheduling_cancel_preserves_prior_results_and_credentials_are_not_serialized() {
    let temp = tempfile::tempdir().unwrap();
    let mut vault = Vault::create(&temp.path().join("vault"), password()).unwrap();
    let initial = create_queue(
        &mut vault,
        "Failure".into(),
        vec![draft("one"), draft("two")],
        None,
    )
    .unwrap();
    let mut calls = 0;
    let result = queue::run_using(
        &mut vault,
        &initial.reference,
        inputs(&initial),
        &Options::default(),
        &Control::default(),
        &|_| {},
        |_, _, _| {
            calls += 1;
            anyhow::bail!("synthetic-secret-that-must-not-enter-a-record")
        },
    )
    .unwrap();
    assert_eq!(calls, 1);
    assert_eq!(items(&result).items[0].state, ItemState::Failed);
    assert_eq!(items(&result).items[1].state, ItemState::Pending);
    assert!(!serde_json::to_string(&result)
        .unwrap()
        .contains("synthetic-secret"));
    let second = create_queue(
        &mut vault,
        "Cancellation".into(),
        vec![draft("done"), draft("not-started")],
        None,
    )
    .unwrap();
    let options = Options::default();
    let result = queue::run_using(
        &mut vault,
        &second.reference,
        inputs(&second),
        &options,
        &Control::default(),
        &|_| {},
        |v, i, o| {
            capture(v, i, o)?;
            options.cancelled.store(true, Ordering::Relaxed);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(items(&result).state, QueueState::Stopped);
    assert_eq!(items(&result).items[0].state, ItemState::Captured);
    assert_eq!(items(&result).items[1].state, ItemState::Pending);
    let mut invalid = serde_json::to_value(draft("no-secret-fields")).unwrap();
    invalid["token"] = serde_json::json!("must-not-be-stored");
    assert!(serde_json::from_value::<Draft>(invalid).is_err());
}
#[test]
fn malformed_latest_records_never_fall_back_or_start_work() {
    let temp = tempfile::tempdir().unwrap();
    let mut vault = Vault::create(&temp.path().join("vault"), password()).unwrap();
    let q = create_queue(&mut vault, "Valid".into(), vec![draft("next")], None).unwrap();
    vault
        .put(
            &format!("refresh-queue-{}-00000001", q.reference.id),
            &b"not a supported record"[..],
        )
        .unwrap();
    assert!(get_queue(&vault, &q.reference.id).is_err());
    assert_eq!(list(&vault, 0, 20).unwrap().unreadable.len(), 1);
    assert!(queue::run_using(
        &mut vault,
        &q.reference,
        inputs(&q),
        &Options::default(),
        &Control::default(),
        &|_| {},
        capture
    )
    .is_err());
}

#[test]
fn preflight_rejects_stale_profiles_duplicate_names_and_changed_review_before_capture() {
    let temp = tempfile::tempdir().unwrap();
    let mut vault = Vault::create(&temp.path().join("vault"), password()).unwrap();
    let profile = save_profile(
        &mut vault,
        None,
        None,
        "Source host".into(),
        Provider::Github,
        None,
    )
    .unwrap();
    let mut d = draft("profile-capture");
    d.source = Source {
        mode: Mode::Https,
        location: "https://github.com/synthetic/repo.git".into(),
    };
    d.profile = Some(profile.reference.clone());
    let initial = create_queue(&mut vault, "Bound".into(), vec![d.clone()], None).unwrap();
    assert!(create_queue(
        &mut vault,
        "Duplicate".into(),
        vec![d.clone(), d.clone()],
        None
    )
    .is_err());
    let mut input = RunInput::local(items(&initial).items[0].attempt_id.clone(), d.clone());
    input.reviewed.source.location = "https://gitlab.com/synthetic/repo.git".into();
    let count = vault.entries().len();
    assert!(queue::run_using(
        &mut vault,
        &initial.reference,
        vec![input],
        &Options::default(),
        &Control::default(),
        &|_| {},
        |_, _, _| panic!("must not contact source")
    )
    .is_err());
    assert_eq!(vault.entries().len(), count);
    save_profile(
        &mut vault,
        Some(&profile.reference.id),
        Some(0),
        "New revision".into(),
        Provider::Github,
        None,
    )
    .unwrap();
    assert!(queue::run_using(
        &mut vault,
        &initial.reference,
        inputs(&initial),
        &Options::default(),
        &Control::default(),
        &|_| {},
        |_, _, _| panic!("must not contact source")
    )
    .is_err());
    let local = create_queue(
        &mut vault,
        "Pause before start".into(),
        vec![draft("no-traffic")],
        None,
    )
    .unwrap();
    let control = Control::default();
    control.pause().unwrap();
    let count = vault.entries().len();
    let same = queue::run_using(
        &mut vault,
        &local.reference,
        inputs(&local),
        &Options::default(),
        &control,
        &|_| {},
        |_, _, _| panic!("paused queue must not start"),
    )
    .unwrap();
    assert_eq!(same.reference, local.reference);
    assert_eq!(vault.entries().len(), count);
}
