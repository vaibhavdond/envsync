mod version;

extern crate validate as validator;

use std::{collections::BTreeMap, fs, io, path::Path};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use validate::Validate;

pub use version::VersionSpec;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct EnvSpec {
    /// Runtime names and expected versions.
    pub versions: BTreeMap<String, VersionSpec>,
    /// Command-line tools and their version requirements.
    pub tools: BTreeMap<String, VersionSpec>,
    /// Required and optional environment variable names and configuration values.
    pub env_vars: EnvVarSpec,
    /// Named Docker containers to check for image, running state, and published port.
    pub services: BTreeMap<String, ServiceSpec>,
    /// Hook and CI preferences recorded in the configuration.
    pub hooks: HooksSpec,
    /// Default presentation options for CLI reports.
    pub output: OutputSpec,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("cannot read environment config: {0}")]
    Read(#[from] io::Error),
    #[error("invalid TOML configuration: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("invalid configuration: {0}")]
    Validation(String),
}

impl EnvSpec {
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let spec: Self = toml::from_str(&fs::read_to_string(path)?)?;
        spec.validate()?;
        Ok(spec)
    }

    pub fn json_schema() -> schemars::Schema {
        schemars::schema_for!(Self)
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        for (name, service) in &self.services {
            service
                .validate()
                .map_err(|error| ConfigError::Validation(format!("services.{name}: {error}")))?;
        }
        for name in self.env_vars.required.iter().chain(&self.env_vars.optional) {
            if name.trim().is_empty() || name.contains(['=', '\0']) {
                return Err(ConfigError::Validation(format!(
                    "invalid environment variable name: {name:?}"
                )));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct EnvVarSpec {
    /// Variables that must have a nonempty value.
    pub required: Vec<String>,
    /// Variables that may be absent.
    pub optional: Vec<String>,
    /// Suggested defaults. Keep secrets out of this file.
    pub defaults: BTreeMap<String, String>,
    /// Configured override values. Keep secrets out of this file.
    pub overrides: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, Validate)]
#[serde(deny_unknown_fields)]
pub struct ServiceSpec {
    /// Expected Docker image reference.
    #[validate(custom(function = "validate_image"))]
    #[schemars(length(min = 1))]
    pub image: String,
    /// Expected published port on the host.
    #[validate(range(min = 1))]
    #[schemars(range(min = 1))]
    pub port: u16,
    /// Custom health check for manual service setup.
    pub health_check: Option<String>,
    /// Environment values for manual service setup.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Volume mappings for manual service setup.
    #[serde(default)]
    pub volumes: Vec<String>,
}

fn validate_image(image: &str) -> Result<(), validate::ValidationError> {
    if image.trim().is_empty() {
        return Err(validate::ValidationError::new("empty_image"));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct HooksSpec {
    /// Records the preference for a pre-commit hook.
    pub pre_commit: bool,
    /// Records the preference for a CI drift gate.
    pub ci_gate: bool,
    /// Records the preference for CI remediation. The current Action only checks drift.
    pub ci_auto_apply: bool,
}

impl Default for HooksSpec {
    fn default() -> Self {
        Self {
            pre_commit: false,
            ci_gate: false,
            ci_auto_apply: true,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct OutputSpec {
    /// Terminal color policy for human reports.
    pub color: Color,
    /// Amount of diagnostic output.
    pub verbosity: Verbosity,
    /// Report format used when the CLI format flag is absent.
    pub format: OutputFormat,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Color {
    #[default]
    Auto,
    Always,
    Never,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Verbosity {
    Quiet,
    #[default]
    Normal,
    Verbose,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OutputFormat {
    #[default]
    Human,
    Json,
    Sarif,
}
