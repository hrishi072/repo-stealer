//! Bounded read-only pages. Only locally constructed API URLs receive credentials.
use crate::{
    http::{Api, Response},
    Access, ApiIssue, Destination, Provider,
};
use anyhow::{ensure, Result};
use repo_stealer_git::{Options, SshUrl};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use url::Url;
const SIZE: usize = 50;
pub const MAX_PAGE: u32 = 100;
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredRepository {
    pub id: String,
    pub path: String,
    pub https_url: String,
    pub ssh_url: Option<String>,
    pub archived: bool,
    pub disabled: bool,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryPage {
    pub provider: Provider,
    pub instance: String,
    pub page: u32,
    pub repositories: Vec<DiscoveredRepository>,
    pub has_more: bool,
    pub reached_end: bool,
    pub issue: Option<ApiIssue>,
}
fn issue(code: &str) -> ApiIssue {
    ApiIssue {
        code: code.into(),
        status: None,
        retry_after_seconds: None,
    }
}
fn page_url(destination: &Destination, page: u32) -> Url {
    let mut url = destination.api_url(match destination.provider {
        Provider::Github => "user/repos",
        Provider::Gitlab => "projects",
    });
    {
        let mut query = url.query_pairs_mut();
        query
            .append_pair("per_page", &SIZE.to_string())
            .append_pair("page", &page.to_string());
        match destination.provider {
            Provider::Github => {
                query
                    .append_pair("sort", "full_name")
                    .append_pair("direction", "asc")
                    .append_pair("affiliation", "owner,collaborator,organization_member");
            }
            Provider::Gitlab => {
                query
                    .append_pair("membership", "true")
                    .append_pair("order_by", "id")
                    .append_pair("sort", "asc");
            }
        }
    }
    url
}
fn same_page(target: &str, expected: &Url) -> bool {
    let Ok(target) = Url::parse(target) else {
        return false;
    };
    let pairs = |url: &Url| {
        url.query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect::<Vec<_>>()
    };
    let actual = pairs(&target);
    let wanted = pairs(expected);
    target.origin() == expected.origin()
        && target.path() == expected.path()
        && target.username().is_empty()
        && target.password().is_none()
        && target.fragment().is_none()
        && actual.len() == wanted.len()
        && actual.iter().collect::<BTreeSet<_>>().len() == actual.len()
        && actual.into_iter().collect::<BTreeMap<_, _>>()
            == wanted.into_iter().collect::<BTreeMap<_, _>>()
}
fn pagination(
    response: &Response,
    destination: &Destination,
    page: u32,
    count: usize,
) -> Result<bool> {
    let mut next = false;
    if let Some(header) = &response.next_page {
        if !header.is_empty() && header != "0" {
            ensure!(header == &(page + 1).to_string(), "Invalid pagination");
            next = true;
        }
    }
    if let Some(header) = &response.links {
        ensure!(header.len() <= 16384, "Invalid pagination");
        let mut found = false;
        let mut inside = false;
        let mut relations = BTreeSet::new();
        for link in header.split(|c| {
            if c == '<' {
                inside = true;
            } else if c == '>' {
                inside = false;
            }
            c == ',' && !inside
        }) {
            let mut parts = link.trim().split(';');
            let target = parts.next().unwrap_or_default().trim();
            ensure!(
                target.starts_with('<') && target.ends_with('>'),
                "Invalid pagination"
            );
            let target = &target[1..target.len() - 1];
            let parsed = Url::parse(target)?;
            let target_page = parsed
                .query_pairs()
                .find(|(k, _)| k == "page")
                .and_then(|(_, v)| v.parse::<u32>().ok())
                .filter(|p| *p > 0)
                .ok_or_else(|| anyhow::anyhow!("Invalid pagination page"))?;
            ensure!(
                same_page(target, &page_url(destination, target_page)),
                "Invalid pagination target"
            );
            let relation = parts
                .find_map(|p| p.trim().strip_prefix("rel="))
                .ok_or_else(|| anyhow::anyhow!("Missing pagination relation"))?
                .trim_matches('"');
            ensure!(
                matches!(relation, "next" | "prev" | "first" | "last")
                    && relations.insert(relation),
                "Invalid pagination relation"
            );
            if relation == "next" {
                ensure!(target_page == page + 1, "Pagination loop");
                found = true;
                next = true;
            }
        }
        if let Some(header) = &response.next_page {
            ensure!(
                found == (!header.is_empty() && header != "0"),
                "Conflicting pagination"
            );
        }
    }

    // A full page without continuation metadata is ambiguous, never an empty account.
    ensure!(next || count < SIZE, "Pagination metadata missing");
    ensure!(!next || count > 0, "Empty continuing page");
    ensure!(!next || page < MAX_PAGE, "Discovery limit reached");
    Ok(next)
}
fn repositories(
    destination: &Destination,
    value: serde_json::Value,
) -> Result<Vec<DiscoveredRepository>> {
    let rows = value
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Invalid page"))?;
    ensure!(rows.len() <= SIZE, "Page exceeds limit");
    let mut ids = BTreeSet::new();
    let mut paths = BTreeSet::new();
    let mut result = Vec::new();
    for value in rows {
        let id = value
            .get("id")
            .and_then(|v| v.as_u64())
            .filter(|id| *id > 0)
            .ok_or_else(|| anyhow::anyhow!("Invalid identity"))?;
        let path = value
            .get(match destination.provider {
                Provider::Github => "full_name",
                Provider::Gitlab => "path_with_namespace",
            })
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Invalid path"))?;
        ensure!(
            ids.insert(id) && paths.insert(path.to_ascii_lowercase()),
            "Duplicate repository"
        );
        let item = Destination::new(
            destination.provider,
            if destination.deployment == "cloud" {
                None
            } else {
                Some(&destination.instance)
            },
            path,
        )?;
        let clone = value
            .get(match destination.provider {
                Provider::Github => "clone_url",
                Provider::Gitlab => "http_url_to_repo",
            })
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing clone URL"))?;
        let https_url = item.approved_clone(path, clone)?;
        let ssh_url = value
            .get(match destination.provider {
                Provider::Github => "ssh_url",
                Provider::Gitlab => "ssh_url_to_repo",
            })
            .filter(|v| !v.is_null())
            .map(|v| -> Result<String> {
                let text = v
                    .as_str()
                    .ok_or_else(|| anyhow::anyhow!("Invalid SSH URL"))?;
                let checked = SshUrl::parse(text)?;
                let ssh_path = if text.starts_with("ssh://") {
                    Url::parse(text)?.path().trim_start_matches('/').to_owned()
                } else {
                    text.split_once(':').unwrap().1.to_owned()
                };
                ensure!(
                    ssh_path == format!("{path}.git"),
                    "SSH repository identity mismatch"
                );
                Ok(checked.as_str().into())
            })
            .transpose()?;
        let archived = value
            .get("archived")
            .and_then(|v| v.as_bool())
            .ok_or_else(|| anyhow::anyhow!("Missing archive status"))?;
        let disabled = match destination.provider {
            Provider::Github => value
                .get("disabled")
                .and_then(|v| v.as_bool())
                .ok_or_else(|| anyhow::anyhow!("Missing disabled status"))?,
            Provider::Gitlab => value
                .get("marked_for_deletion_on")
                .is_some_and(|v| !v.is_null()),
        };
        result.push(DiscoveredRepository {
            id: id.to_string(),
            path: path.into(),
            https_url,
            ssh_url,
            archived,
            disabled,
        });
    }
    Ok(result)
}
pub fn discover(
    provider: Provider,
    instance: Option<&str>,
    page: u32,
    access: &Access,
    ca: Option<&Path>,
    options: &Options,
) -> Result<DiscoveryPage> {
    ensure!(
        (1..=MAX_PAGE).contains(&page),
        "Discovery page must be 1..100"
    );
    let destination = Destination::new(provider, instance, "fixture/repository")?;
    let mut result = DiscoveryPage {
        provider,
        instance: destination.instance.clone(),
        page,
        repositories: vec![],
        has_more: false,
        reached_end: false,
        issue: None,
    };
    let api = Api::new(Some(access), ca, options)?;
    options.report("Reading one provider repository page");
    match api.get(page_url(&destination, page)) {
        Err(error) => result.issue = Some(error),
        Ok(response) => match repositories(&destination, response.value.clone()) {
            Err(_) => result.issue = Some(issue("invalid_discovery_page")),
            Ok(rows) => {
                match pagination(&response, &destination, page, rows.len()) {
                    Ok(next) => {
                        result.has_more = next;
                        result.reached_end = !next;
                    }
                    Err(_) => {
                        result.issue = Some(issue(if page == MAX_PAGE {
                            "discovery_limit_reached"
                        } else {
                            "pagination_unverified"
                        }))
                    }
                }
                result.repositories = rows;
            }
        },
    }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cloud_and_prefixed_routes_keep_identity_and_membership_scope() {
        for provider in [Provider::Github, Provider::Gitlab] {
            let cloud = Destination::new(provider, None, "owner/repo").unwrap();
            assert!(page_url(&cloud, 1)
                .as_str()
                .starts_with(if provider == Provider::Github {
                    "https://api.github.com/user/repos?"
                } else {
                    "https://gitlab.com/api/v4/projects?"
                }));
            let d = Destination::new(provider, Some("https://git.example/platform"), "owner/repo")
                .unwrap();
            let expected = page_url(&d, 2);
            assert!(expected.path().starts_with("/platform/api/"));
            assert!(same_page(expected.as_str(), &expected));
            for bad in [
                expected.as_str().replace("git.example", "external.invalid"),
                expected.as_str().replace("page=2", "page=1"),
                expected.as_str().replace("/platform/", "/other/"),
                format!("{}&page=2", expected),
            ] {
                assert!(!same_page(&bad, &expected));
            }
            let response = Response {
                value: serde_json::json!([]),
                next: true,
                classic_write_scopes: false,
                next_page: Some("2".into()),
                links: Some(format!("<{expected}>; rel=\"next\"")),
            };
            assert!(pagination(&response, &d, 1, 1).unwrap());
            assert!(pagination(&response, &d, 2, 1).is_err());
            let response = Response {
                links: Some("<https://external.invalid/steal>; rel=\"next\"".into()),
                ..response
            };
            assert!(pagination(&response, &d, 1, 1).is_err());
        }
    }
    #[test]
    fn pagination_refuses_missing_conflicting_malformed_and_excessive_continuation() {
        let d = Destination::new(
            Provider::Gitlab,
            Some("https://git.example/prefix"),
            "owner/repo",
        )
        .unwrap();
        let empty = Response {
            value: serde_json::json!([]),
            next: false,
            classic_write_scopes: false,
            next_page: None,
            links: None,
        };
        assert!(!pagination(&empty, &d, 1, 0).unwrap());
        assert!(pagination(&empty, &d, 1, 50).is_err());
        for links in [
            "invalid".to_owned(),
            format!("<{}>; rel=\"next\"", page_url(&d, 2)),
            format!(
                "<{}>; rel=\"last\"",
                "https://external.invalid/steal?page=2"
            ),
        ] {
            let response = Response {
                links: Some(links),
                next_page: Some(String::new()),
                ..Response {
                    value: serde_json::json!([]),
                    next: false,
                    classic_write_scopes: false,
                    next_page: None,
                    links: None,
                }
            };
            assert!(pagination(&response, &d, 1, 1).is_err());
        }
        let response = Response {
            next_page: Some("101".into()),
            ..empty
        };
        assert!(pagination(&response, &d, 100, 1).is_err());
    }
    #[test]
    fn repository_rows_reject_untrusted_clones_duplicates_and_mismatched_ssh() {
        let d = Destination::new(Provider::Github, None, "owner/repo").unwrap();
        let row = serde_json::json!({"id":1,"full_name":"owner/repo","clone_url":"https://github.com/owner/repo.git","ssh_url":"git@ssh.example:owner/repo.git","archived":false,"disabled":false});
        assert_eq!(
            repositories(&d, serde_json::json!([row])).unwrap()[0].id,
            "1"
        );
        assert!(repositories(&d, serde_json::json!([row, row])).is_err());
        for (key, value) in [
            ("clone_url", "https://external.invalid/owner/repo.git"),
            ("ssh_url", "git@github.com:other/repo.git"),
            ("full_name", "../repo"),
        ] {
            let mut bad = row.clone();
            bad[key] = value.into();
            assert!(repositories(&d, serde_json::json!([bad])).is_err());
        }
    }
}
