# EnvSync Stage 3 — Build

## BUILD plan

### User

We're starting Stage 3 — BUILD. We'll build the full EnvSync project in 3 phases within this conversation. Keep the full architecture in mind across phases.\
\
\## Overall BUILD Plan (3 Phases)\
\
\*\*Phase 1:\*\* Workspace + envsync-config + envsync-core (Detector trait + NodeDetector)\
\*\*Phase 2:\*\* envsync-cli (all commands) + envsync-action\
\*\*Phase 3:\*\* Workspace Cargo.toml (complete) + CI + integration tests + final polish\
\
All phases share the same workspace. Each phase builds on the previous. Use "[build]" commit prefix for all.

### Codex

Ready for Phase 1. We’ll build the workspace foundation, `envsync-config`, and `envsync-core` with the `Detector` trait and `NodeDetector`. I’ll use `SPEC.md` as the contract, keep the crate interfaces ready for the CLI and Action in Phase 2, and use the `[build]` prefix for every build commit.

## Phase 1

### User

Phase 1 — BUILD: Workspace + envsync-config + envsync-core\
\
Create Cargo workspace at ./ with 3 crates:\
\
\### 1. envsync-config\
\- EnvSpec struct: versions, tools, env_vars, services, hooks, output\
\- VersionSpec enum: Exact(String), Range(String), Latest with matches(actual) handling >=, ^, \~\
\- EnvVarSpec: required, optional, defaults, overrides\
\- ServiceSpec: image, port, health_check, env, volumes\
\- HooksSpec: pre_commit, ci_gate, ci_auto_apply (defaults true)\
\- OutputSpec: color, verbosity, format (defaults auto/normal/human)\
\- from_file(path) and json_schema() methods\
\- Use serde, schemars, validate, toml\
\
\### 2. envsync-core\
\- Detector trait: name, detect(root), priority\
\- VersionInfo: version, source, path\
\- Source enum: Nvmrc, NodeVersion, ToolVersions, Mise, Volta, Fnm, Nvm, Asdf, Pyenv, Conda, Sdkman, Rvm, GoEnv, Rustup, Cargo, System\
\- DetectedEnvironment: runtimes, tools, env_vars, services\
\- ServiceStatus: running, version, port\
\- Diff/DiffEntry with category, key, expected, actual, severity (Error/Warning/Info), fix_hint\
\- Differ with diff(spec, actual) → Diff\
\- NodeDetector checking 8 sources in priority: .nvmrc → .node-version → .tool-versions → mise.toml → volta → fnm → nvm → asdf\
\- (Stubs for Python/Go/Rust/Java/Bun/Deno detectors)\
\
\### Workspace Cargo.toml\
Shared deps: serde, schemars, thiserror, semver, toml, validate, which, dirs, serde_json\
\
\---\
\
All commits with "[build]" prefix. Push when done.\
\
Let me know when Phase 1 compiles.

### Codex update

I’ll check the spec and Rust tooling, then build and verify the workspace, config crate, and core crate before committing Phase 1.

### Codex update

The config and core code are in place. I used `envsync-cli` as the third workspace member with a placeholder entry point. Node detection reports the active binary version separately from the first usable pin or manager selection, so a matching pin can’t hide drift.

### Codex update

The code compiled, but the first test link failed on a Windows library pulled in by `which` 7. I switched to `which` 8, which drops that dependency, and I’m rerunning the workspace tests.

### Codex update

The Windows GNU build succeeded and all three tests passed. I’ll commit the verified files and push them to GitHub.

### Codex

**Phase 1 compiles.** The workspace built on Windows with the GNU toolchain, all three tests passed, and formatting checks passed.

`envsync-config` loads and validates TOML, matches version constraints, and generates JSON Schema. `envsync-core` provides the detector and diff types, checks all eight Node sources in the requested order, and reports the active `node --version` separately. The six other runtime detectors are stubs, and `envsync-cli` is the third workspace member with a placeholder entry point for Phase 2.

Cargo reports one warning for `dirs`, which is declared as a shared dependency and has no Phase 1 consumer.

Pushed `[build] Add workspace, config schema, and Node detection` (`d1ad94e`) to `master`. The working tree is clean. [View the commit on GitHub](https://github.com/vaibhavdond/envsync/commit/d1ad94e16733e5049c41690b322659aa1bf72e33)

## Phase 2

### User

Phase 2 — BUILD: envsync-cli + envsync-action\
\
\### envsync-cli (bin: envsync)\
\- clap v4 with subcommands: check, apply, init, doctor, dashboard, completions, schema\
\- Global flags: --config, --verbose, --color (auto/always/never), --format (human/json/sarif)\
\- check: detect all → diff → print human/json/sarif → exit 1 on error\
\- apply --dry-run: prints fix scripts (sh + pwsh) without executing\
\- apply: prompts confirmation → executes sh script\
\- init: creates envsync.toml from spec defaults\
\- doctor: placeholder for self-diagnostics\
\- dashboard: ratatui TUI showing drift table (q to quit)\
\- completions: generates shell completions\
\- schema: prints JSON Schema\
\- Use: clap, anstyle, indicatif, colored, ratatui, crossterm, serde_json\
\
\### envsync-action\
\- Dockerfile: rust:1.82-slim builder → distroless runtime\
\- action.yml: inputs config, fail-on-drift; runs \`envsync check --format sarif\`\
\
\---\
\
All commits with "[build]" prefix. Push when done.\
\
Let me know when Phase 2 compiles.

### Codex update

I’ll inspect the Phase 1 interfaces and dependency versions, then implement the CLI and Action, build and test them, and push the Phase 2 commit.

### Codex update

The CLI commands and Action wrapper are in place. The fix plan automates supported Docker service changes and leaves runtimes, tools, credentials, and custom services as manual steps. I’m checking the dependency lockfile against the Action’s Rust 1.82 builder.

### Codex update

The workspace tests passed with Rust 1.82. I’m now checking the command behavior, including both Action drift settings and whether `apply --dry-run` leaves the environment untouched.

### Codex

**Phase 2 compiles.** All seven CLI commands and the GitHub Action wrapper are implemented. Both binaries built on Windows with Rust 1.82, all workspace tests passed, and the Linux target passed `cargo check`.

Smoke tests verified the three report formats, Action exit codes, dashboard quit behavior, and dry-run, cancellation, and confirmed apply against a mock Docker binary. Apply automates supported Docker service fixes and prints manual steps for the remaining drift.

The Action checks the environment inside its container. The Docker image itself remains unverified because Docker is unavailable locally.

Pushed `[build] Implement EnvSync CLI and Docker Action` (`b601cd6`) to `master`. The working tree is clean. [View the commit](https://github.com/vaibhavdond/envsync/commit/b601cd60d42a4ed3c4ff79dcf7dc98503518937e)

## Phase 3

### User

Phase 3 — BUILD: Complete Workspace + CI + Tests + Polish\
\
\### 1. Complete Workspace Cargo.toml\
Add missing dependencies for CLI crate:\
\- clap = { workspace = true }\
\- anstyle = { workspace = true }\
\- indicatif = { workspace = true }\
\- colored = { workspace = true }\
\- ratatui = "0.28"\
\- crossterm = "0.28"\
\- serde_json = { workspace = true }\
\
\### 2. GitHub Actions CI (.github/workflows/ci.yml)\
Matrix: ubuntu-latest, macos-latest, windows-latest\
Steps: checkout, rust-toolchain, build, fmt --check, clippy -D warnings, test, cargo-audit, cargo-deny\
\
\### 3. Integration Tests (tests/integration/drift_test.rs)\
\- Test Node version drift detection\
\- Test fix script generation (--dry-run)\
\- Fixture projects with known drift scenarios\
\
\### 4. Polish\
\- Complete Python/Go/Rust/Java/Bun/Deno detectors in envsync-core\
\- Add SARIF output formatting\
\- Fix any clippy warnings\
\- Ensure all clap commands work end-to-end\
\
\### 5. Release Prep (optional but recommended)\
\- release-plz.toml for automated changelog\
\- GitHub Release workflow template\
\
\---\
\
All commits with "[build]" prefix. Push when done.\
\
Let me know when Phase 3 compiles and all tests pass.

### Codex update

I’ll check the current workspace, then add the CI matrix and drift fixtures, polish the detectors and SARIF output, and verify Phase 3 before pushing.

### Codex update

The CI matrix, release template, and drift fixtures are in place. SARIF findings now point to the relevant TOML values. I’m running the tests that check active Node drift and verify that dry-run leaves the mock service unchanged.

### Codex update

The Rust 1.82 build passed locally, along with all nine tests and strict Clippy. I’ve pushed the commit and will check the hosted matrix, dependency scans, and Docker Action smoke test.

### Codex

**Phase 3 compiles, and all nine tests passed on Linux, macOS, and Windows.** Formatting and strict Clippy passed across the matrix. CI also built the Rust 1.82 Docker Action and verified SARIF output and both drift-gating modes. [CI run](https://github.com/vaibhavdond/envsync/actions/runs/46402004429)

Added fixture-backed tests for Node drift and side-effect-free dry runs, completed the six runtime detectors, and added TOML line and column locations to SARIF findings. The optional draft-release workflow and `release-plz.toml` are in place.

Both dependency checks passed. `cargo audit` reported five informational notices for transitive dependencies. [Audit log](https://github.com/vaibhavdond/envsync/actions/runs/46402004429/job/141790570961)

Pushed commit `81cbf0a` to `master`. The working tree is clean. [View the commit](https://github.com/vaibhavdond/envsync/commit/81cbf0a5e551574b113e80831e9a6c214e93cf4f)
