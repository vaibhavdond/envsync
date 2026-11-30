use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

use semver::Version;
use serde::Deserialize;

use crate::{Detector, Source, VersionInfo};

const PRIORITY: &[Source] = &[
    Source::Nvmrc,
    Source::NodeVersion,
    Source::ToolVersions,
    Source::Mise,
    Source::Volta,
    Source::Fnm,
    Source::Nvm,
    Source::Asdf,
];

#[derive(Debug, Clone, Copy, Default)]
pub struct NodeDetector;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NodeDetection {
    pub active: Option<VersionInfo>,
    pub selection: Option<VersionInfo>,
    pub diagnostics: Vec<String>,
}

impl Detector for NodeDetector {
    fn name(&self) -> &'static str {
        "node"
    }

    fn detect(&self, root: &Path) -> Option<VersionInfo> {
        self.inspect(root).active
    }

    fn priority(&self) -> &'static [Source] {
        PRIORITY
    }
}

impl NodeDetector {
    pub fn inspect(&self, root: &Path) -> NodeDetection {
        let mut diagnostics = Vec::new();
        let selection = PRIORITY
            .iter()
            .copied()
            .find_map(|source| match selection(root, source) {
                Ok(selection) => selection,
                Err(error) => {
                    diagnostics.push(error);
                    None
                }
            });
        let active = which::which("node").ok().and_then(|path| {
            let observation = command_output(&path, &["--version"], root)
                .and_then(|output| normalize_version(&output));
            if observation.is_none() {
                diagnostics.push("node --version did not return a valid version".into());
            }
            observation.map(|version| VersionInfo {
                version,
                source: Source::System,
                path: Some(path),
            })
        });
        NodeDetection {
            active,
            selection,
            diagnostics,
        }
    }
}

fn selection(root: &Path, source: Source) -> Result<Option<VersionInfo>, String> {
    let filename = match source {
        Source::Nvmrc => ".nvmrc",
        Source::NodeVersion => ".node-version",
        Source::ToolVersions => ".tool-versions",
        Source::Mise => "mise.toml",
        Source::Volta => "package.json",
        Source::Fnm => return Ok(manager_selection(root, source, "fnm", &["current"])),
        Source::Nvm => return Ok(nvm_selection(root)),
        Source::Asdf => {
            return Ok(manager_selection(
                root,
                source,
                "asdf",
                &["current", "nodejs"],
            ))
        }
        _ => return Ok(None),
    };
    let path = root.join(filename);
    let input = match fs::read_to_string(&path) {
        Ok(input) => input,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let candidate = match source {
        Source::Nvmrc | Source::NodeVersion => Some(
            input
                .lines()
                .map(|line| line.split('#').next().unwrap_or_default().trim())
                .find(|line| !line.is_empty())
                .unwrap_or_default()
                .to_owned(),
        ),
        Source::ToolVersions => input.lines().find_map(|line| {
            let mut fields = line.split('#').next()?.split_whitespace();
            (fields.next()? == "nodejs").then(|| fields.next().unwrap_or_default().to_owned())
        }),
        Source::Mise => {
            let config: MiseConfig =
                toml::from_str(&input).map_err(|_| format!("{}: invalid TOML", path.display()))?;
            config.tools.node.map(|node| match node {
                MiseNode::Version(version) | MiseNode::Options { version } => version,
            })
        }
        Source::Volta => {
            let config: PackageJson = serde_json::from_str(&input)
                .map_err(|_| format!("{}: invalid package.json or Volta pin", path.display()))?;
            config.volta.and_then(|volta| volta.node)
        }
        _ => None,
    };
    candidate
        .map(|candidate| {
            let version = normalize_selection(&candidate, source)
                .ok_or_else(|| format!("{}: invalid Node version declaration", path.display()))?;
            Ok(VersionInfo {
                version,
                source,
                path: Some(path),
            })
        })
        .transpose()
}

#[derive(Deserialize)]
struct MiseConfig {
    #[serde(default)]
    tools: MiseTools,
}

#[derive(Default, Deserialize)]
struct MiseTools {
    node: Option<MiseNode>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum MiseNode {
    Version(String),
    Options { version: String },
}

#[derive(Deserialize)]
struct PackageJson {
    volta: Option<VoltaConfig>,
}

#[derive(Deserialize)]
struct VoltaConfig {
    node: Option<String>,
}

fn normalize_selection(value: &str, source: Source) -> Option<String> {
    let value = value.trim();
    normalize_version(value).or_else(|| {
        let numeric = value.strip_prefix('v').unwrap_or(value);
        let short_version = matches!(numeric.split('.').count(), 1 | 2)
            && numeric.split('.').all(|part| part.parse::<u64>().is_ok());
        let lts_alias = matches!(source, Source::Nvmrc | Source::Mise)
            && (matches!(value, "node" | "stable" | "lts" | "latest")
                || value.strip_prefix("lts/").is_some_and(|alias| {
                    alias == "*"
                        || (!alias.is_empty()
                            && alias.bytes().all(|byte| byte.is_ascii_alphabetic()))
                }));
        (short_version || lts_alias).then(|| value.to_owned())
    })
}

fn normalize_version(value: &str) -> Option<String> {
    let value = value.trim();
    Version::parse(value.strip_prefix('v').unwrap_or(value))
        .ok()
        .map(|version| version.to_string())
}

fn command_output(path: &Path, args: &[&str], root: &Path) -> Option<String> {
    let output = Command::new(path)
        .args(args)
        .current_dir(root)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}

fn manager_selection(
    root: &Path,
    source: Source,
    command: &str,
    args: &[&str],
) -> Option<VersionInfo> {
    let path = which::which(command).ok()?;
    let output = command_output(&path, args, root)?;
    let mut fields = output.split_whitespace();
    let first = fields.next()?;
    let candidate = if source == Source::Asdf && first == "nodejs" {
        fields.next()?
    } else {
        first
    };
    let version = normalize_version(candidate)?;
    Some(VersionInfo {
        version,
        source,
        path: Some(path),
    })
}

fn nvm_selection(root: &Path) -> Option<VersionInfo> {
    manager_selection(root, Source::Nvm, "nvm", &["current"]).or_else(|| {
        // POSIX nvm is a shell function. Inspect its exported active bin path without sourcing it.
        let path = PathBuf::from(env::var_os("NVM_BIN")?);
        if which::which("node").ok()?.parent()? != path {
            return None;
        }
        let version = normalize_version(path.parent()?.file_name()?.to_str()?)?;
        Some(VersionInfo {
            version,
            source: Source::Nvm,
            path: Some(path),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_aliases_are_context_and_cannot_be_observed_versions() {
        assert_eq!(
            normalize_selection("lts/*", Source::Nvmrc).as_deref(),
            Some("lts/*")
        );
        assert_eq!(
            normalize_selection("22", Source::NodeVersion).as_deref(),
            Some("22")
        );
        assert_eq!(normalize_selection("incorrect", Source::Nvmrc), None);
        assert_eq!(normalize_version("22"), None);
        assert_eq!(normalize_version("lts/*"), None);
        assert_eq!(normalize_version("v22.12.0").as_deref(), Some("22.12.0"));
    }
}
