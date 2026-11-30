# EnvSync specification

## 1. Vision

EnvSync is a local-first CLI that uses one repository-owned `envsync.toml` to detect environment drift, preview and apply fixes, and enforce the same expectations in CI.

- `envsync check` compares the declared environment with the current one. It reports expected and observed values, redacts environment variable values, and exits with `0` for a clean check, `1` for drift, or `2` when configuration or detection prevents a complete check.
- `envsync apply --dry-run` previews a platform-appropriate fix script without making changes. `envsync apply` runs supported fixes and checks the resulting state again. Missing secrets require user input outside EnvSync and are reported by variable name.
- CI runs the same check in read-only mode. A required GitHub status check gates merges, and SARIF output can surface findings in GitHub code scanning. Local detection and preview work offline. Applying a fix may require downloading dependencies or images.

## 2. Config schema

```toml
[versions]
node = "22.12.0"
python = "3.13.0"
go = "1.23.1"
rust = "1.82.0"

[tools]
docker = ">=27.0"
kubectl = ">=1.30"

[env_vars]
required = ["DATABASE_URL", "REDIS_URL"]
optional = ["LOG_LEVEL"]
[env_vars.defaults]
LOG_LEVEL = "info"

[services]
postgres = { image = "postgres:16", port = 5432 }
redis = { image = "redis:7-alpine", port = 6379 }

[hooks]
pre_commit = true
ci_gate = true
```

| Section | Meaning |
|---|---|
| `versions` | Exact runtime versions expected in the active environment. |
| `tools` | Version constraints for command-line dependencies. A missing tool fails the check. |
| `env_vars` | Required variables must be present and nonempty. Optional variables may be absent. Defaults supply proposed values for unset variables during remediation. |
| `services` | Named dependencies with a declared container image and host port. The check reports missing or stopped services, image drift, and port mismatches. |
| `hooks` | Opt-ins for generated pre-commit and CI gate setup. The check itself leaves repository and machine state untouched. |

## 3. Architecture

| Workspace crate | Responsibility |
|---|---|
| `config` | Parse and validate TOML, define typed config and constraints, and generate JSON Schema with schemars. |
| `core` | Probe runtimes, tools, variables, and services. Compute drift and produce structured fix plans shared by local and CI callers. |
| `cli` | Use clap v4 for commands and exit codes, render reports and fix previews, execute supported fixes, and provide the ratatui dashboard. |
| `action` | Adapt core findings to GitHub Actions status and SARIF output using the same detection rules as the CLI. |

`core` depends on `config`. Both `cli` and `action` consume `core` so local checks and the CI gate share one implementation. GitHub Actions runs the workspace test matrix on Linux, macOS, and Windows.

## 4. Node detector priority

Inspect Node version declarations and manager selections in this order:

1. `.nvmrc`
2. `.node-version`
3. `.tool-versions` (`nodejs` entry)
4. `mise.toml` (`[tools].node`)
5. Volta (`package.json` Volta pin)
6. fnm
7. nvm
8. asdf

The first usable source provides project or manager context for diagnostics and fix suggestions. A missing source allows the next probe. A malformed declaration produces a diagnostic and the search continues. Independently, `node --version` reports what actually runs in the current environment. EnvSync compares that active version with `[versions].node` in `envsync.toml` even when every source is absent or a source disagrees.

## 5. Four-week plan

| Week | Deliverables | Verification |
|---|---|---|
| 1 | Config and JSON Schema, Node detector, `envsync check`, and the GitHub Actions build and test matrix. | A sample config validates, and Node checks distinguish matching, mismatched, and missing installations. |
| 2 | All runtime, tool, environment variable, and service detectors, plus expected-versus-actual diffs and `apply` with dry-run. | Representative drift produces a preview without side effects. Supported fixes can be applied and verified by a subsequent check. |
| 3 | GitHub Action with SARIF, installers, user docs, and a ratatui dashboard. | An example workflow fails on drift, installation smoke checks pass, and the dashboard shows the same findings as the CLI. |
| 4 | Cross-platform polish, Evidence Pack, and the public runnable release. | Verify release artifacts, complete `AGENTS.md`, and link evidence for all eight lifecycle stages. |

## 6. Risks

| Risk | Mitigation |
|---|---|
| Cross-platform scripts | Render explicit POSIX and PowerShell variants. Pass arguments directly during execution where possible and test quoting, paths with spaces, and failure reporting on the CI matrix. |
| Detector edge cases | Test conflicting and malformed pins, missing binaries, shell-only version managers, and cases where the active runtime differs from the selected manager version. |
| Evidence Pack gaps | Capture Codex prompts and replies as each stage closes. Link relevant commits and record model choices, verification results, and human decisions alongside the transcript. |
