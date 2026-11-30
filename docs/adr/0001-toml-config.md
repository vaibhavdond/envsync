# ADR 0001 · Use TOML for the environment specification

**Status** Accepted

## Context

Developers edit and review a repository-owned file containing version constraints, required variables, and service settings. The format needs to make small changes easy to read in a pull request.

## Decision

Use TOML for `envsync.toml` and deserialize it into the typed Rust config. Validate the parsed values before scanning. Generate JSON Schema for editor integrations and automation.

TOML offers comments and section headers that fit a configuration file edited by hand. JSON is widely supported and works well for generated reports, but standard JSON has no comments. YAML also supports comments, with indentation, implicit typing, and additional constructs that EnvSync would have to define and test.

## Consequences

Config edits stay readable in Git. Integrations that produce TOML must serialize values with the TOML quoting and table rules. GitHub Actions metadata and workflow files use YAML because GitHub expects that format.
