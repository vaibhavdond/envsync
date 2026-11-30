use std::{fmt, str::FromStr};

use schemars::JsonSchema;
use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};

/// Exact semantic version, a range such as `>=27.0`, `^1.2` or `~1.2`, or `latest` to accept any valid installed version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String")]
pub enum VersionSpec {
    Exact(String),
    Range(String),
    Latest,
}

impl VersionSpec {
    /// Match an observed version without consulting a registry.
    /// Latest accepts any valid installed version during an offline check.
    pub fn matches(&self, actual: &str) -> bool {
        let Some(actual) = parse_version(actual) else {
            return false;
        };
        match self {
            Self::Exact(expected) => parse_version(expected)
                .is_some_and(|expected| expected.cmp_precedence(&actual).is_eq()),
            Self::Range(requirement) => {
                VersionReq::parse(requirement).is_ok_and(|requirement| requirement.matches(&actual))
            }
            Self::Latest => true,
        }
    }
}

impl FromStr for VersionSpec {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.trim();
        if input == "latest" {
            return Ok(Self::Latest);
        }
        if parse_version(input).is_some() {
            return Ok(Self::Exact(input.to_owned()));
        }
        VersionReq::parse(input)
            .map(|_| Self::Range(input.to_owned()))
            .map_err(|error| format!("invalid version specification {input:?}: {error}"))
    }
}

impl TryFrom<String> for VersionSpec {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<VersionSpec> for String {
    fn from(spec: VersionSpec) -> Self {
        match spec {
            VersionSpec::Exact(value) | VersionSpec::Range(value) => value,
            VersionSpec::Latest => "latest".to_owned(),
        }
    }
}

impl fmt::Display for VersionSpec {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exact(value) | Self::Range(value) => formatter.write_str(value),
            Self::Latest => formatter.write_str("latest"),
        }
    }
}

fn parse_version(input: &str) -> Option<Version> {
    let input = input.trim();
    let input = input.strip_prefix('v').unwrap_or(input);
    Version::parse(input).ok().or_else(|| {
        // Some probes report a major and minor version without a patch.
        let (number, suffix) = input.split_at(input.find(['-', '+']).unwrap_or(input.len()));
        let (major, minor) = number.split_once('.')?;
        Version::parse(&format!("{major}.{minor}.0{suffix}")).ok()
    })
}
