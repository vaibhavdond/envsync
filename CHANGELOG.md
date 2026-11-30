# Changelog

## Unreleased

## 0.1.1

The GitHub release includes three native archives, a Sigstore-signed checksum manifest, and a matching VS Code package. Registry publication is pending crates.io account email verification and selection of an npm package name.

- Enabled publication of the four MIT-licensed workspace crates to crates.io on tagged releases. The `vaibhavdond-envsync` package installs the `envsync` executable.
- Added the `@envsync/cli` npm wrapper. Its version follows the Cargo workspace version, and its installer verifies the native release archive with SHA-256.
- Included the MIT license in each distributed archive and released a matching VS Code package.

## 0.1.0

Initial release. Entries summarize the repository’s stage-prefixed commit history.

### Added

- A typed TOML environment specification with exact versions, ranges, and generated JSON Schema.
- Runtime, tool, variable presence, and Docker service drift checks with human, JSON, and SARIF output.
- POSIX and PowerShell fix previews, confirmed Docker fixes, terminal dashboard, and shell completions.
- A Docker-based GitHub Action, cross-platform CI, and tagged GitHub releases with signed checksum manifests.
- Fixture-driven smoke tests, property tests, parser fuzzing, and per-crate coverage gates.
- Architecture decision records, install and CLI guides, checked-in JSON Schema, and VS Code integration.
- Homebrew and Scoop installers for the `v0.1.0` archives.

### Fixed

- Fuzz jobs target GNU Linux for AddressSanitizer compatibility.
- Tarpaulin coverage gates count each library crate’s own production files.
