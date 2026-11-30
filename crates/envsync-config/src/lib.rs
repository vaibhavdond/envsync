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
    pub versions: BTreeMap<String, VersionSpec>,
    pub tools: BTreeMap<String, VersionSpec>,
    pub env_vars: EnvVarSpec,
    pub services: BTreeMap<String, ServiceSpec>,
    pub hooks: HooksSpec,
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
    pub required: Vec<String>,
    pub optional: Vec<String>,
    pub defaults: BTreeMap<String, String>,
    pub overrides: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, Validate)]
#[serde(deny_unknown_fields)]
pub struct ServiceSpec {
    #[validate(custom(function = "validate_image"))]
    #[schemars(length(min = 1))]
    pub image: String,
    #[validate(range(min = 1))]
    #[schemars(range(min = 1))]
    pub port: u16,
    pub health_check: Option<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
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
    pub pre_commit: bool,
    pub ci_gate: bool,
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
    pub color: Color,
    pub verbosity: Verbosity,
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
