use std::collections::BTreeMap;

use envsync_config::{EnvSpec, VersionSpec};
use serde::{Deserialize, Serialize};

use crate::{DetectedEnvironment, VersionInfo};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diff {
    pub entries: Vec<DiffEntry>,
}

impl Diff {
    pub fn has_errors(&self) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.severity == Severity::Error)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffEntry {
    pub category: Category,
    pub key: String,
    pub expected: String,
    pub actual: Option<String>,
    pub severity: Severity,
    pub fix_hint: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Runtime,
    Tool,
    EnvVar,
    Service,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

pub struct Differ;

impl Differ {
    pub fn diff(spec: &EnvSpec, actual: &DetectedEnvironment) -> Diff {
        let mut entries = Vec::new();
        entries.extend(version_drift(
            Category::Runtime,
            &spec.versions,
            &actual.runtimes,
        ));
        entries.extend(version_drift(Category::Tool, &spec.tools, &actual.tools));
        for name in &spec.env_vars.required {
            if actual.env_vars.get(name) != Some(&true) {
                entries.push(DiffEntry {
                    category: Category::EnvVar,
                    key: name.clone(),
                    expected: "set and nonempty".into(),
                    actual: None,
                    severity: Severity::Error,
                    fix_hint: format!("Set {name} in the environment."),
                });
            }
        }
        for (name, expected) in &spec.services {
            let observed = actual.services.get(name);
            if observed.is_some_and(|status| {
                status.running
                    && status.version.as_deref() == Some(expected.image.as_str())
                    && status.port == Some(expected.port)
            }) {
                continue;
            }
            entries.push(DiffEntry {
                category: Category::Service,
                key: name.clone(),
                expected: format!("running {} on port {}", expected.image, expected.port),
                actual: observed.map(|status| {
                    let state = if status.running { "running" } else { "stopped" };
                    let image = status.version.as_deref().unwrap_or("unknown image");
                    let port = status
                        .port
                        .map_or_else(|| "unknown".into(), |port| port.to_string());
                    format!("{state} {image} on port {port}")
                }),
                severity: Severity::Error,
                fix_hint: format!("Start or reconfigure the {name} service."),
            });
        }
        Diff { entries }
    }
}

fn version_drift<'a>(
    category: Category,
    expected: &'a BTreeMap<String, VersionSpec>,
    observed: &'a BTreeMap<String, VersionInfo>,
) -> impl Iterator<Item = DiffEntry> + 'a {
    expected.iter().filter_map(move |(key, version)| {
        let actual = observed.get(key).map(|info| info.version.as_str());
        if actual.is_some_and(|actual| version.matches(actual)) {
            return None;
        }
        Some(DiffEntry {
            category,
            key: key.clone(),
            expected: version.to_string(),
            actual: actual.map(str::to_owned),
            severity: Severity::Error,
            fix_hint: format!("Install or select a version of {key} matching {version}."),
        })
    })
}
