use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::Path,
};

use colored::Colorize;
use envsync_config::OutputFormat;
use envsync_core::{Category, Diff, Severity};
use serde_json::json;
use toml::Spanned;

use crate::{printable, sarif_path, Result};

pub fn print(diff: &Diff, format: OutputFormat, config: &Path) -> Result<()> {
    let mut output = io::stdout().lock();
    match format {
        OutputFormat::Json => {
            serde_json::to_writer_pretty(&mut output, diff)?;
            writeln!(output)?;
        }
        OutputFormat::Sarif => {
            serde_json::to_writer_pretty(&mut output, &sarif(diff, config))?;
            writeln!(output)?;
        }
        OutputFormat::Human if diff.entries.is_empty() => {
            writeln!(
                output,
                "{}",
                "Environment matches the specification.".green()
            )?;
        }
        OutputFormat::Human => {
            for entry in &diff.entries {
                let label = match entry.severity {
                    Severity::Error => "error".red(),
                    Severity::Warning => "warning".yellow(),
                    Severity::Info => "info".cyan(),
                };
                writeln!(
                    output,
                    "{label} {} {}: expected {}, observed {}",
                    category(entry.category),
                    printable(&entry.key),
                    printable(&entry.expected),
                    printable(entry.actual.as_deref().unwrap_or("missing"))
                )?;
                writeln!(output, "  {}", printable(&entry.fix_hint))?;
            }
        }
    }
    Ok(())
}

pub fn category(category: Category) -> &'static str {
    match category {
        Category::Runtime => "runtime",
        Category::Tool => "tool",
        Category::EnvVar => "env_var",
        Category::Service => "service",
    }
}

fn sarif(diff: &Diff, config: &Path) -> serde_json::Value {
    let uri = sarif_path(config);
    let source = fs::read_to_string(config).ok();
    let locations = source.as_deref().and_then(ConfigLocations::parse);
    let categories = [
        Category::Runtime,
        Category::Tool,
        Category::EnvVar,
        Category::Service,
    ];
    let rules: Vec<_> = categories.into_iter().map(|item| {
        let name = category(item);
        json!({
            "id": format!("envsync/{name}"),
            "name": format!("{name} drift"),
            "shortDescription": {"text": format!("Declared {name} requirement differs from the environment")}
        })
    }).collect();
    let results: Vec<_> = diff.entries.iter().map(|entry| {
        let level = match entry.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "note",
        };
        let mut location = json!({"artifactLocation": {"uri": uri}});
        if let Some((line, column)) = locations.as_ref().and_then(|locations| {
            locations.position(entry.category, &entry.key)
        }) {
            location["region"] = json!({"startLine": line, "startColumn": column});
        }
        json!({
            "ruleId": format!("envsync/{}", category(entry.category)),
            "level": level,
            "message": {"text": format!(
                "{}: expected {}, observed {}. {}",
                entry.key, entry.expected, entry.actual.as_deref().unwrap_or("missing"), entry.fix_hint
            )},
            "locations": [{"physicalLocation": location}]
        })
    }).collect();
    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {"driver": {"name": "EnvSync", "version": env!("CARGO_PKG_VERSION"), "rules": rules}},
            "results": results
        }]
    })
}

struct ConfigLocations<'a> {
    text: &'a str,
    tables: SpannedConfig,
}

impl<'a> ConfigLocations<'a> {
    fn parse(text: &'a str) -> Option<Self> {
        Some(Self {
            text,
            tables: toml::from_str(text).ok()?,
        })
    }

    fn position(&self, category: Category, key: &str) -> Option<(usize, usize)> {
        let location = match category {
            Category::Runtime => self.tables.versions.get(key)?.span(),
            Category::Tool => self.tables.tools.get(key)?.span(),
            Category::Service => self.tables.services.get(key)?.span(),
            Category::EnvVar => self
                .tables
                .env_vars
                .required
                .iter()
                .find(|value| value.get_ref() == key)?
                .span(),
        };
        let prefix = self.text.get(..location.start)?;
        let line = prefix.bytes().filter(|&byte| byte == b'\n').count() + 1;
        let column = prefix.rsplit('\n').next()?.chars().count() + 1;
        Some((line, column))
    }
}

#[derive(Default, serde::Deserialize)]
#[serde(default)]
struct SpannedConfig {
    versions: BTreeMap<String, Spanned<String>>,
    tools: BTreeMap<String, Spanned<String>>,
    services: BTreeMap<String, Spanned<toml::Value>>,
    env_vars: RequiredLocations,
}

#[derive(Default, serde::Deserialize)]
#[serde(default)]
struct RequiredLocations {
    required: Vec<Spanned<String>>,
}
