mod detectors;
mod diff;
#[cfg(all(test, unix))]
mod process_tests;
mod scan;

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

pub use detectors::{
    BunDetector, DenoDetector, GoDetector, JavaDetector, NodeDetection, NodeDetector,
    PythonDetector, RustDetector,
};
pub use diff::{Category, Diff, DiffEntry, Differ, Severity};
pub use scan::{scan, Scan, ScanError};

pub trait Detector {
    fn name(&self) -> &'static str;
    fn detect(&self, root: &Path) -> Option<VersionInfo>;
    fn priority(&self) -> &'static [Source];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionInfo {
    pub version: String,
    pub source: Source,
    pub path: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Nvmrc,
    NodeVersion,
    ToolVersions,
    Mise,
    Volta,
    Fnm,
    Nvm,
    Asdf,
    Pyenv,
    Conda,
    Sdkman,
    Rvm,
    GoEnv,
    Rustup,
    Cargo,
    System,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DetectedEnvironment {
    pub runtimes: BTreeMap<String, VersionInfo>,
    pub tools: BTreeMap<String, VersionInfo>,
    /// Presence of a nonempty value, without retaining the value itself.
    pub env_vars: BTreeMap<String, bool>,
    pub services: BTreeMap<String, ServiceStatus>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceStatus {
    pub running: bool,
    /// The observed container image reference, when available.
    pub version: Option<String>,
    pub port: Option<u16>,
}
