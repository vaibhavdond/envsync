use std::{
    collections::{BTreeMap, BTreeSet},
    env, io,
    path::Path,
    process::Command,
};

use envsync_config::EnvSpec;
use semver::Version;
use serde::Deserialize;
use thiserror::Error;

use crate::{DetectedEnvironment, NodeDetector, ServiceStatus, Source, VersionInfo};

#[derive(Debug, Default)]
pub struct Scan {
    pub actual: DetectedEnvironment,
    pub diagnostics: Vec<String>,
}

#[derive(Debug, Error)]
pub enum ScanError {
    #[error("invalid executable name {0:?}")]
    InvalidName(String),
    #[error("cannot execute {command}: {source}")]
    Execute { command: String, source: io::Error },
    #[error("could not complete {0}")]
    Probe(String),
    #[error("could not parse Docker container information: {0}")]
    DockerResponse(#[from] serde_json::Error),
}

pub fn scan(spec: &EnvSpec, root: &Path) -> Result<Scan, ScanError> {
    let mut scan = Scan::default();
    for name in spec.versions.keys() {
        let version = if name == "node" {
            let node = NodeDetector.inspect(root);
            scan.diagnostics.extend(node.diagnostics);
            if let Some(selection) = node.selection {
                scan.diagnostics.push(format!(
                    "Node selection is {} from {:?}",
                    selection.version, selection.source
                ));
            }
            if node.active.is_none() && which::which("node").is_ok() {
                return Err(ScanError::Probe("node --version".into()));
            }
            node.active
        } else {
            probe_runtime(name, root)?
        };
        if let Some(version) = version {
            scan.actual.runtimes.insert(name.clone(), version);
        }
    }
    for name in spec.tools.keys() {
        let args: &[&str] = match name.as_str() {
            "kubectl" => &["version", "--client", "-o", "json"],
            _ => &["--version"],
        };
        if let Some(version) = probe_version(name, args, root)? {
            scan.actual.tools.insert(name.clone(), version);
        }
    }
    for name in spec.env_vars.required.iter().chain(&spec.env_vars.optional) {
        let present = env::var_os(name).is_some_and(|value| !value.is_empty());
        scan.actual.env_vars.insert(name.clone(), present);
    }
    scan.actual.services = scan_services(spec, root)?;
    Ok(scan)
}

pub(crate) fn probe_runtime(name: &str, root: &Path) -> Result<Option<VersionInfo>, ScanError> {
    if name == "python" && cfg!(windows) {
        return match probe_version("python", &["--version"], root)? {
            Some(version) => Ok(Some(version)),
            None => probe_version("py", &["--version"], root),
        };
    }
    let (exec, args): (&str, &[&str]) = match name {
        "go" => ("go", &["version"]),
        "rust" => ("rustc", &["--version"]),
        "java" => ("java", &["-version"]),
        "python" if !cfg!(windows) && which::which("python3").is_ok() => {
            ("python3", &["--version"])
        }
        _ => (name, &["--version"]),
    };
    probe_version(exec, args, root)
}

fn probe_version(exec: &str, args: &[&str], root: &Path) -> Result<Option<VersionInfo>, ScanError> {
    if exec.is_empty()
        || !exec.as_bytes()[0].is_ascii_alphanumeric()
        || !exec
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
    {
        return Err(ScanError::InvalidName(exec.to_owned()));
    }
    let Ok(path) = which::which(exec) else {
        return Ok(None);
    };
    let mut command = Command::new(&path);
    command.args(args).current_dir(root);
    if exec == "go" {
        command.env("GOTOOLCHAIN", "local");
    }
    let output = command.output();
    // An unused Windows Store Python alias may be present on PATH without an interpreter.
    if cfg!(windows)
        && exec == "python"
        && path
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("WindowsApps"))
        && !output.as_ref().is_ok_and(|output| output.status.success())
    {
        return Ok(None);
    }
    let output = output.map_err(|source| ScanError::Execute {
        command: exec.to_owned(),
        source,
    })?;
    if !output.status.success() {
        return Err(ScanError::Probe(format!("{exec} {}", args.join(" "))));
    }
    let version = if exec == "kubectl" {
        let data: serde_json::Value = serde_json::from_slice(&output.stdout)
            .map_err(|_| ScanError::Probe("kubectl client version response".to_owned()))?;
        data["clientVersion"]["gitVersion"]
            .as_str()
            .and_then(|token| parse_version(exec, token))
    } else {
        [output.stdout, output.stderr]
            .iter()
            .find_map(|bytes| version_from_banner(exec, &String::from_utf8_lossy(bytes)))
    };
    let version = version.ok_or_else(|| ScanError::Probe(format!("{exec} version response")))?;
    Ok(Some(VersionInfo {
        version,
        source: Source::System,
        path: Some(path),
    }))
}

fn version_from_banner(exec: &str, banner: &str) -> Option<String> {
    if exec == "java" {
        return banner.lines().find_map(|line| {
            let mut fields = line.split_whitespace();
            if !matches!(fields.next()?, "openjdk" | "java") {
                return None;
            }
            let token = fields.next()?;
            parse_version(
                exec,
                if token == "version" {
                    fields.next()?
                } else {
                    token
                },
            )
        });
    }
    if exec == "deno" {
        return banner.lines().find_map(|line| {
            let mut fields = line.split_whitespace();
            (fields.next()? == "deno").then_some(())?;
            parse_version(exec, fields.next()?)
        });
    }
    banner
        .split_whitespace()
        .find_map(|token| parse_version(exec, token))
}

fn parse_version(exec: &str, token: &str) -> Option<String> {
    let token = token.trim_matches(['"', ',', '(', ')']);
    if exec == "java" {
        if let Some(update) = token.strip_prefix("1.8.0_") {
            return Version::parse(&format!("8.0.{update}"))
                .ok()
                .map(|value| value.to_string());
        }
        if let Some((main, build)) = token.rsplit_once('.') {
            if Version::parse(main).is_ok() && build.bytes().all(|byte| byte.is_ascii_digit()) {
                return Version::parse(&format!("{main}+{build}"))
                    .ok()
                    .map(|value| value.to_string());
            }
        }
    }
    let token = token
        .strip_prefix("go")
        .or_else(|| token.strip_prefix('v'))
        .unwrap_or(token);
    if let Ok(version) = Version::parse(token) {
        return Some(version.to_string());
    }
    let channels: &[(&str, &str)] = match exec {
        "go" => &[("beta", "beta"), ("rc", "rc")],
        "python" | "python3" | "py" => &[("a", "alpha"), ("b", "beta"), ("rc", "rc")],
        _ => &[],
    };
    for &(marker, channel) in channels {
        if let Some((base, sequence)) = token.split_once(marker) {
            if let Ok(sequence) = sequence.parse::<u64>() {
                let base = parse_release(base)?;
                return Version::parse(&format!("{base}-{channel}.{sequence}"))
                    .ok()
                    .map(|value| value.to_string());
            }
        }
    }
    parse_release(token).map(|value| value.to_string())
}

fn parse_release(token: &str) -> Option<Version> {
    if let Ok(version) = Version::parse(token) {
        return Some(version);
    }
    // Go and some tools omit the patch in their initial release.
    let (major, minor) = token.split_once('.')?;
    if major.bytes().all(|byte| byte.is_ascii_digit())
        && minor.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Version::parse(&format!("{token}.0")).ok();
    }
    None
}

fn scan_services(
    spec: &EnvSpec,
    root: &Path,
) -> Result<BTreeMap<String, ServiceStatus>, ScanError> {
    let mut services = BTreeMap::new();
    if spec.services.is_empty() {
        return Ok(services);
    }
    let Ok(docker) = which::which("docker") else {
        return Ok(services);
    };
    let listed = docker_output(
        &docker,
        &["container", "ls", "--all", "--format", "{{.Names}}"],
        root,
    )?;
    let listed = String::from_utf8_lossy(&listed);
    let names: BTreeSet<_> = listed.lines().collect();
    for (name, expected) in &spec.services {
        if !names.contains(name.as_str()) {
            continue;
        }
        let output = docker_output(&docker, &["container", "inspect", "--", name], root)?;
        let response: Vec<Container> = serde_json::from_slice(&output)?;
        let container = response
            .into_iter()
            .next()
            .ok_or_else(|| ScanError::Probe("Docker container inspection".into()))?;
        let ports: Vec<u16> = container
            .host_config
            .port_bindings
            .iter()
            .flat_map(BTreeMap::values)
            .flatten()
            .flatten()
            .filter_map(|binding| binding.host_port.parse().ok())
            .collect();
        let port = ports
            .iter()
            .copied()
            .find(|port| *port == expected.port)
            .or_else(|| ports.first().copied());
        services.insert(
            name.clone(),
            ServiceStatus {
                running: container.state.running,
                version: Some(container.config.image),
                port,
            },
        );
    }
    Ok(services)
}

fn docker_output(docker: &Path, args: &[&str], root: &Path) -> Result<Vec<u8>, ScanError> {
    let output = Command::new(docker)
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|source| ScanError::Execute {
            command: "docker".into(),
            source,
        })?;
    if !output.status.success() {
        return Err(ScanError::Probe(format!("docker {}", args.join(" "))));
    }
    Ok(output.stdout)
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Container {
    state: ContainerState,
    config: ContainerConfig,
    host_config: HostConfig,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct ContainerState {
    running: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct ContainerConfig {
    image: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct HostConfig {
    port_bindings: Option<BTreeMap<String, Option<Vec<PortBinding>>>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct PortBinding {
    host_port: String,
}

#[cfg(test)]
mod tests {
    use super::version_from_banner;

    #[test]
    fn normalizes_runtime_version_banners() {
        let cases = [
            ("python3", "Python 3.14.0rc2", "3.14.0-rc.2"),
            ("go", "go version go1.25rc1 linux/amd64", "1.25.0-rc.1"),
            ("go", "go version go1.25 windows/amd64", "1.25.0"),
            ("rustc", "rustc 1.82.0 (f6e511eec 2024-10-15)", "1.82.0"),
            ("java", "java version \"1.8.0_442\"", "8.0.442"),
            (
                "java",
                "openjdk version \"21.0.3.1\" 2024-04-16",
                "21.0.3+1",
            ),
            ("bun", "1.2.1", "1.2.1"),
            ("deno", "v8 13.0.0\ndeno 2.1.3", "2.1.3"),
        ];
        for (exec, banner, expected) in cases {
            assert_eq!(version_from_banner(exec, banner).as_deref(), Some(expected));
        }
    }
}
