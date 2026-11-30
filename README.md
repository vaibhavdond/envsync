# EnvSync

EnvSync is a local-first CLI that detects development environment drift, previews fixes, and gates CI from one TOML file.

[![CI](https://github.com/vaibhavdond/envsync/actions/workflows/ci.yml/badge.svg)](https://github.com/vaibhavdond/envsync/actions/workflows/ci.yml)
[![Coverage](https://github.com/vaibhavdond/envsync/actions/workflows/coverage.yml/badge.svg)](https://github.com/vaibhavdond/envsync/actions/workflows/coverage.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Workspace crate version: 0.1.1](https://img.shields.io/badge/crate-0.1.1-blue)](Cargo.toml)

## Install

| Channel | Availability |
| --- | --- |
| Homebrew | Apple Silicon macOS and x86-64 Linux via the [EnvSync tap](https://github.com/vaibhavdond/homebrew-tap) |
| Scoop | x86-64 Windows via the [EnvSync bucket](https://github.com/vaibhavdond/scoop-bucket) |
| Cargo | `cargo install vaibhavdond-envsync` once crates.io publication is complete. You can build from source now with Rust 1.82+. |
| npm | `npm install -g @envsync/cli` once npm publication is complete. The wrapper downloads the platform binary. |
| Binary | Download a signed-checksum release archive for your platform |

[v0.1.1 binaries and signed checksums](https://github.com/vaibhavdond/envsync/releases/tag/v0.1.1)

### Homebrew

```sh
brew tap vaibhavdond/tap
brew install envsync
```

### Scoop

```powershell
scoop bucket add envsync https://github.com/vaibhavdond/scoop-bucket
scoop install envsync
```

### Cargo

Crates.io publication is pending for v0.1.1. Once published, install the `vaibhavdond-envsync` crate. It installs the `envsync` executable.

```sh
cargo install vaibhavdond-envsync
envsync --version
```

For a source install, run this from the repository root.

```sh
cargo install --locked --path crates/envsync-cli
envsync --version
```

### Standalone binaries

For a release archive, extract it and place the executable on your PATH. The release includes `sha256sums.txt` and a Sigstore bundle. Verify the bundle before comparing the archive’s SHA-256 hash. This example verifies the `v0.1.1` checksum manifest.

```sh
cosign verify-blob --bundle sha256sums.txt.sigstore.json \
  --certificate-identity 'https://github.com/vaibhavdond/envsync/.github/workflows/release.yml@refs/tags/v0.1.1' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  sha256sums.txt
```

Use `sha256sum` on Linux, `shasum -a 256` on macOS, or `Get-FileHash -Algorithm SHA256` on Windows to calculate the archive hash. Compare it with the entry for that filename in the verified manifest.

### npm

npm publication is pending for v0.1.1. Once published, install the wrapper globally.

```sh
npm install -g @envsync/cli
envsync --version
```

The wrapper requires Node.js 22 or newer and `tar` on PATH. It downloads the native binary for its package version and verifies the archive checksum. [Wrapper documentation](npm/README.md)

## Quickstart

```sh
envsync init
```

Edit `envsync.toml` to match your project, then check drift and preview the fix plan.

```sh
envsync check
envsync apply --dry-run
envsync apply
envsync check
```

Run `apply` if you want to execute the supported changes. Its confirmation defaults to **No**. Execution uses `sh`, available on Windows through Git for Windows. Use `check` in CI. Exit code `1` indicates drift and `2` indicates a configuration or probe error.

## Configuration

```toml
#:schema https://raw.githubusercontent.com/vaibhavdond/envsync/master/schemas/envsync.schema.json
[versions]
node = "22.12.0"

[tools]
docker = ">=27.0"

[env_vars]
required = ["REDIS_URL"]
optional = ["LOG_LEVEL"]

[env_vars.defaults]
LOG_LEVEL = "info"

[services]
redis = { image = "redis:7-alpine", port = 6379 }

[output]
format = "human"
```

Provide required environment variables through your shell or CI secret store. EnvSync reports whether they are present. Service checks look up named Docker containers and compare their image, running state, and published port.

[JSON Schema](schemas/envsync.schema.json)

## Commands

| Command | Purpose |
| --- | --- |
| [`check`](docs/cli/check.md) | Detect drift and emit human, JSON, or SARIF results. |
| [`apply`](docs/cli/apply.md) | Preview or confirm supported fixes. |
| [`init`](docs/cli/init.md) | Write an example configuration. |
| [`doctor`](docs/cli/doctor.md) | Print the version and the status of self-diagnostics. |
| [`dashboard`](docs/cli/dashboard.md) | Show drift in a terminal table. |
| [`completions`](docs/cli/completions.md) | Generate shell completions. |
| [`schema`](docs/cli/schema.md) | Print the configuration JSON Schema. |

[Full CLI reference](docs/cli-reference.md)

## VS Code

Install the EnvSync VSIX for TOML highlighting and configuration hover through its Tombi dependency. The extension recognizes `envsync.toml` and `.envsync.toml`. For a dotfile specifically, pass `--config .envsync.toml` to the CLI.

[VS Code instructions](editor/vscode/README.md)

## Test coverage

The Coverage workflow measures production line coverage with Cargo Tarpaulin and requires at least 90% in each of `envsync-config` and `envsync-core`. Each run publishes JSON and HTML reports as the `tarpaulin-coverage` artifact.

[Changelog](CHANGELOG.md)

## Contest evidence

[Submission checklist and Evidence Pack generator](.github/contest-checklist.md) · [Codex stage logs](codex-logs/)
