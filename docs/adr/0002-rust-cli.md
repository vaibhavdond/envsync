# ADR 0002 · Build the CLI in Rust

**Status** Accepted

## Context

EnvSync needs a distributable CLI for Linux, macOS, and Windows. The CLI and the GitHub Action also need to agree on configuration, drift classification, and exit codes.

## Decision

Use Rust and a Cargo workspace with separate config, core, CLI, and Action crates. Clap handles argument parsing, and the Action invokes the same CLI binary shipped to users.

Go could also deliver a native binary and offers a straightforward cross-build story. Rust fits the chosen typed config and validation stack, and lets the CLI reuse the same drift model in its terminal dashboard. Node offers a familiar ecosystem for development tooling, but distributing a Node CLI requires a runtime or a bundled executable.

## Consequences

Users can run a platform binary without provisioning a language runtime first. Contributors need a Rust toolchain, and release builds need platform-specific targets and verification. The Action builder uses Rust 1.82, so changes to the dependency lockfile must keep that build working.
