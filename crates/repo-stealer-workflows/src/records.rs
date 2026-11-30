use super::*;
use repo_stealer_vault::{Entry, Vault};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Write},
};
const LIMIT: u64 = 1024 * 1024;
const PROFILES: &str = "connection-profile";
const QUEUES: &str = "refresh-queue";
fn name(prefix: &str, id: &str, revision: u32) -> String {
    format!("{prefix}-{id}-{revision:08}")
}
fn prefix(data: &Data) -> &'static str {
    match data {
        Data::ConnectionProfile(_) => PROFILES,
        Data::RefreshQueue(_) => QUEUES,
    }
}
fn latest<'a>(vault: &'a Vault, prefix: &str) -> Result<BTreeMap<String, (u32, &'a Entry)>> {
    let mut result = BTreeMap::new();
    let mut count = 0;
    let marker = format!("{prefix}-");
    for entry in vault.entries() {
        let Some(tail) = entry.name.strip_prefix(&marker) else {
            continue;
        };
        let Some((id, revision)) = tail.split_once('-') else {
            continue;
        };
        if !valid_id(id) || revision.len() != 8 || !revision.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let revision = revision.parse::<u32>()?;
        count += 1;
        ensure!(count <= 10000, "Workflow journal limit reached");
        if result.get(id).is_none_or(|(old, _)| revision > *old) {
            result.insert(id.to_owned(), (revision, entry));
        }
    }
    Ok(result)
}
struct Bounded(zeroize::Zeroizing<Vec<u8>>);
impl Write for Bounded {
    fn write(&mut self, input: &[u8]) -> io::Result<usize> {
        if self.0.len() + input.len() > LIMIT as usize {
            return Err(io::Error::other("Workflow record exceeds limit"));
        }
        self.0.extend_from_slice(input);
        Ok(input.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
fn read(vault: &Vault, prefix: &str, id: &str) -> Result<View> {
    ensure!(valid_id(id), "Invalid workflow identity");
    let entries = latest(vault, prefix)?;
    let (revision, entry) = entries
        .get(id)
        .ok_or_else(|| anyhow::anyhow!("Workflow record unavailable"))?;
    ensure!(entry.size <= LIMIT, "Workflow record exceeds limit");
    let mut plain = Bounded(zeroize::Zeroizing::new(Vec::new()));
    vault.read(&entry.name, &mut plain)?;
    let record: Record = serde_json::from_slice(&plain.0)?;
    validate(&record)?;
    ensure!(
        record.id == id && record.revision == *revision && self::prefix(&record.data) == prefix,
        "Workflow identity mismatch"
    );
    if *revision > 0 {
        let previous_name = name(prefix, id, revision - 1);
        let previous = vault
            .entries()
            .iter()
            .position(|e| e.name == previous_name)
            .ok_or_else(|| anyhow::anyhow!("Workflow history missing"))?;
        let current = vault
            .entries()
            .iter()
            .position(|e| e.id == entry.id)
            .unwrap();
        ensure!(
            previous < current
                && record.previous_sha256.as_deref() == Some(&vault.entries()[previous].sha256),
            "Workflow history changed"
        );
    }
    Ok(View {
        reference: Reference {
            id: id.into(),
            revision: *revision,
            sha256: entry.sha256.clone(),
        },
        record,
    })
}
pub(crate) fn save(vault: &mut Vault, old: Option<&Reference>, data: Data) -> Result<View> {
    let prefix = prefix(&data);
    let (id, revision, previous_sha256) = if let Some(old) = old {
        validate_reference(old)?;
        let current = read(vault, prefix, &old.id)?;
        ensure!(
            current.reference == *old,
            "Workflow changed; reload and review again"
        );
        (
            old.id.clone(),
            old.revision
                .checked_add(1)
                .ok_or_else(|| anyhow::anyhow!("Revision limit reached"))?,
            Some(old.sha256.clone()),
        )
    } else {
        (super::id()?, 0, None)
    };
    let record = Record {
        schema: 1,
        id: id.clone(),
        revision,
        previous_sha256,
        data,
    };
    validate(&record)?;
    let marker = format!("{prefix}-");
    ensure!(
        vault
            .entries()
            .iter()
            .filter(|e| e.name.starts_with(&marker))
            .count()
            < 10000,
        "Workflow journal limit reached"
    );
    let bytes = zeroize::Zeroizing::new(serde_json::to_vec(&record)?);
    ensure!(
        bytes.len() <= LIMIT as usize,
        "Workflow record exceeds limit"
    );
    let kind = match record.data {
        Data::ConnectionProfile(_) => RecordKind::ConnectionProfile,
        Data::RefreshQueue(_) => RecordKind::RefreshQueue,
    };
    vault.put_typed(
        &name(prefix, &id, revision),
        RecordInfo::new(kind),
        bytes.as_slice(),
    )?;
    read(vault, prefix, &id)
}
pub fn save_profile(
    vault: &mut Vault,
    id: Option<&str>,
    revision: Option<u32>,
    label_value: String,
    provider: Provider,
    instance: Option<&str>,
) -> Result<View> {
    label(&label_value)?;
    ensure!(
        id.is_some() == revision.is_some(),
        "Profile revision required"
    );
    let old = if let Some(id) = id {
        let old = read(vault, PROFILES, id)?;
        ensure!(
            old.reference.revision == revision.unwrap()
                && matches!(old.record.data, Data::ConnectionProfile(Some(_))),
            "Profile changed or removed; reload it"
        );
        Some(old.reference)
    } else {
        let active = latest(vault, PROFILES)?
            .keys()
            .filter(|id| {
                read(vault, PROFILES, id)
                    .is_ok_and(|v| matches!(v.record.data, Data::ConnectionProfile(Some(_))))
            })
            .count();
        ensure!(active < MAX_ITEMS, "At most 100 active connection profiles");
        None
    };
    let destination = Destination::new(provider, instance, "fixture/repository")?;
    save(
        vault,
        old.as_ref(),
        Data::ConnectionProfile(Some(Profile {
            label: label_value,
            provider,
            instance: destination.instance,
            cloud: instance.is_none(),
        })),
    )
}
pub fn remove_profile(vault: &mut Vault, id: &str, revision: u32) -> Result<View> {
    let old = read(vault, PROFILES, id)?;
    ensure!(
        old.reference.revision == revision
            && matches!(old.record.data, Data::ConnectionProfile(Some(_))),
        "Profile changed or removed; reload it"
    );
    save(vault, Some(&old.reference), Data::ConnectionProfile(None))
}
pub(crate) fn profile_binding(vault: &Vault, draft: &Draft) -> Result<()> {
    let Some(binding) = &draft.profile else {
        return Ok(());
    };
    let profile = read(vault, PROFILES, &binding.id)?;
    ensure!(
        profile.reference == *binding,
        "Connection profile changed; review a new queue attempt"
    );
    let Data::ConnectionProfile(Some(profile)) = profile.record.data else {
        anyhow::bail!("Connection profile removed; review a new queue attempt")
    };
    ensure!(
        draft.source.mode == Mode::Https,
        "Provider profiles bind HTTPS sources only"
    );
    let source = url::Url::parse(RemoteUrl::parse(&draft.source.location)?.as_str())?;
    let base = url::Url::parse(&profile.instance)?;
    ensure!(
        source.origin() == base.origin() && source.path().starts_with(base.path()),
        "Source is outside the reviewed provider instance"
    );
    Ok(())
}
pub fn create_queue(
    vault: &mut Vault,
    label_value: String,
    items: Vec<Draft>,
    retry_of: Option<Reference>,
) -> Result<View> {
    label(&label_value)?;
    ensure!(
        (1..=MAX_ITEMS).contains(&items.len()),
        "Queue must have 1..100 items"
    );
    let previous = if let Some(reference) = &retry_of {
        let previous = raw_queue(vault, &reference.id)?;
        ensure!(
            previous.reference == *reference,
            "Previous queue changed; reload it"
        );
        Some(previous)
    } else {
        None
    };
    let mut names = BTreeSet::new();
    let mut attempts = BTreeSet::new();
    for item in &items {
        validate_draft(item)?;
        profile_binding(vault, item)?;
        ensure!(
            names.insert(&item.name) && !vault.entries().iter().any(|e| e.name == item.name),
            "Choose unique new snapshot names before capture"
        );
        if let Some(previous) = &previous {
            let Data::RefreshQueue(queue) = &previous.record.data else {
                unreachable!()
            };
            let attempt = item
                .previous_attempt
                .as_deref()
                .ok_or_else(|| anyhow::anyhow!("Select an unfinished previous attempt"))?;
            ensure!(
                attempts.insert(attempt)
                    && queue
                        .items
                        .iter()
                        .any(|i| i.attempt_id == attempt && i.state != ItemState::Captured),
                "Only unfinished attempts can be requeued"
            );
        } else {
            ensure!(
                item.previous_attempt.is_none(),
                "Previous attempt requires its queue reference"
            );
        }
    }
    let items = items
        .into_iter()
        .map(|draft| {
            Ok(QueueItem {
                attempt_id: super::id()?,
                draft,
                state: ItemState::Pending,
                snapshot: None,
                failure: None,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    save(
        vault,
        None,
        Data::RefreshQueue(Queue {
            label: label_value,
            state: QueueState::Paused,
            retry_of,
            items,
        }),
    )
}
pub(crate) fn raw_queue(vault: &Vault, id: &str) -> Result<View> {
    read(vault, QUEUES, id)
}
pub fn get_queue(vault: &Vault, id: &str) -> Result<View> {
    let mut view = raw_queue(vault, id)?;
    if let Data::RefreshQueue(queue) = &mut view.record.data {
        if queue.state == QueueState::Running {
            queue.state = QueueState::Interrupted;
            for item in &mut queue.items {
                if item.state == ItemState::Running {
                    item.state = ItemState::NeedsReview;
                    item.failure = Some("capture_outcome_unknown".into());
                }
            }
        }
    }
    Ok(view)
}
pub fn list(vault: &Vault, offset: usize, limit: usize) -> Result<Overview> {
    ensure!((1..=100).contains(&limit), "Invalid workflow page");
    let mut result = Overview {
        profiles: vec![],
        queues: vec![],
        total_queues: 0,
        unreadable: vec![],
    };
    for id in latest(vault, PROFILES)?.keys() {
        match read(vault, PROFILES, id) {
            Ok(view) if matches!(view.record.data, Data::ConnectionProfile(Some(_))) => {
                ensure!(result.profiles.len() < MAX_ITEMS, "Too many profiles");
                result.profiles.push(view)
            }
            Ok(_) => {}
            Err(_) => {
                if result.unreadable.len() < 100 {
                    result.unreadable.push(Unreadable {
                        id: id.clone(),
                        record_type: "connection_profile".into(),
                    });
                }
            }
        }
    }
    let queues = latest(vault, QUEUES)?;
    result.total_queues = queues.len();
    for id in queues.keys().skip(offset).take(limit) {
        match get_queue(vault, id) {
            Ok(view) => {
                let Data::RefreshQueue(queue) = view.record.data else {
                    unreachable!()
                };
                result.queues.push(QueueSummary {
                    reference: view.reference,
                    label: queue.label,
                    state: queue.state,
                    captured: queue
                        .items
                        .iter()
                        .filter(|i| i.state == ItemState::Captured)
                        .count(),
                    total: queue.items.len(),
                });
            }
            Err(_) => result.unreadable.push(Unreadable {
                id: id.clone(),
                record_type: "refresh_queue".into(),
            }),
        }
    }
    Ok(result)
}

pub(crate) fn connection(vault: &Vault, reference: &Reference) -> Result<Profile> {
    let view = read(vault, PROFILES, &reference.id)?;
    ensure!(
        view.reference == *reference,
        "Connection profile changed; select and review it again"
    );
    match view.record.data {
        Data::ConnectionProfile(Some(profile)) => Ok(profile),
        _ => anyhow::bail!("Connection profile removed"),
    }
}
