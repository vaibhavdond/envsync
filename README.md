# EnvSync

EnvSync is a local-first CLI that detects development environment drift, previews fixes, and gates CI from one TOML file.

[![CI](https://github.com/vaibhavdond/envsync/actions/workflows/ci.yml/badge.svg)](https://github.com/vaibhavdond/envsync/actions/workflows/ci.yml)
[![Coverage](https://github.com/vaibhavdond/envsync/actions/workflows/coverage.yml/badge.svg)](https://github.com/vaibhavdond/envsync/actions/workflows/coverage.yml)
![License: unspecified](https://img.shields.io/badge/license-unspecified-lightgrey)
[![Workspace crate version: 0.1.0](https://img.shields.io/badge/crate-0.1.0-blue)](Cargo.toml)

## Install

| Channel | Availability |
| --- | --- |
| Homebrew | Listing pending |
| Scoop | Listing pending |
| npm | Package pending |
| Cargo | Install from a checkout with Rust 1.82 or newer |
| Binary | Download the Ubuntu, macOS, or Windows artifact from the verified CI run. GitHub requires sign-in for artifact downloads. |

[Verified binary artifacts](https://github.com/vaibhavdond/envsync/actions/runs/46408581895#artifacts)

From the repository root, install with Cargo.

```sh
cargo install --locked --path crates/envsync-cli
envsync --version
```

For a CI artifact, extract it and place the executable on your PATH. On macOS or Linux, restore its executable permission with `chmod +x envsync`.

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
