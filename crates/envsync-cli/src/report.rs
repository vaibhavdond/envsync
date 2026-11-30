use std::{
    io::{self, Write},
    path::Path,
};

use colored::Colorize;
use envsync_config::OutputFormat;
use envsync_core::{Category, Diff, Severity};
use serde_json::json;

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
        json!({
            "ruleId": format!("envsync/{}", category(entry.category)),
            "level": level,
            "message": {"text": format!(
                "{}: expected {}, observed {}. {}",
                entry.key, entry.expected, entry.actual.as_deref().unwrap_or("missing"), entry.fix_hint
            )},
            "locations": [{"physicalLocation": {"artifactLocation": {"uri": uri}}}]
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
