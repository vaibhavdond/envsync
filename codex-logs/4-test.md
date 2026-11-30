# Stage 4: TEST — Evidence Log

## Summary

- The completed BUILD workspace compiled and passed tests on Linux, macOS, and Windows.
- Tarpaulin line coverage reached 100% for `envsync-config` and 93.35% for `envsync-core`, exceeding the 90% threshold for each crate. [Coverage run](https://github.com/vaibhavdond/envsync/actions/runs/46404463108)
- The initial GitHub Actions fuzz job failed while targeting `x86_64-unknown-linux-musl`.
- **Fixed** in `9840d14`. Both fuzz targets now build for `x86_64-unknown-linux-gnu` in CI. [Fix commit](https://github.com/vaibhavdond/envsync/commit/9840d14a4d92038bed71a78c6036617df31c75c1)
- The corrected `ubuntu-latest` fuzz job completed 10,000 runs per target without crashes. [Fuzz job](https://github.com/vaibhavdond/envsync/actions/runs/46404463224/job/141799066854)

## Key Fix

- `.github/workflows/ci.yml` passes `--target x86_64-unknown-linux-gnu` to both fuzz commands. The GNU target avoids the musl static-libc incompatibility with AddressSanitizer.

## Verification

- `cargo test --workspace --locked` passed on all three GitHub runners. The local Windows run also passed with Rust 1.82 and `--offline`. The hosted run included strict Clippy with `--all-targets` and native binary smoke tests. [CI run](https://github.com/vaibhavdond/envsync/actions/runs/46404463224)
- `cargo fuzz run` completed 10,000 iterations per target on the Ubuntu GitHub runner. Local verification covered the Windows build, workspace tests, and CLI smoke checks. [Fuzz job](https://github.com/vaibhavdond/envsync/actions/runs/46404463224/job/141799066854)

## Conversation

### Verify and harden

#### User

Stage 4 — TEST: Verify & Harden\
\
\### 1. Test Coverage Report\
\- Run \`cargo tarpaulin\` → ensure ≥90% on envsync-core, envsync-config\
\- Add coverage badge to README\
\
\### 2. Property-Based Tests\
\- Add \`proptest\` tests for VersionSpec::matches() with random semver strings\
\- Test semver edge cases (pre-release, build metadata, invalid)\
\
\### 3. Cross-Platform Verification\
\- Confirm CI matrix (ubuntu/mac/windows) all green\
\- Test binary on each OS locally or via CI artifacts\
\
\### 4. Fuzzing (Optional but Recommended)\
\- \`cargo fuzz\` on TOML parser / version parser\
\- Fix any crashes\
\
\### 5. Smoke Tests (Manual)\
\- \`envsync check\` on clean project\
\- \`envsync check\` on drifted project\
\- \`envsync apply --dry-run\` → verify script correctness\
\- \`envsync apply\` with confirmation\
\- \`envsync dashboard\` → q to quit\
\- \`envsync schema\` → valid JSON Schema\
\- \`envsync init\` → creates valid envsync.toml\
\
\---\
\
All commits with "[test]" prefix. Push when done.\
\
Let me know when complete.

#### Codex update

I’ll inspect the existing coverage and CI setup, then add the property tests, run smoke tests on all three platforms, and verify the 90% thresholds before reporting completion.

#### Codex update

The coverage workflow now gates each library crate separately at 90%. The Windows dashboard responded to `q` and restored the terminal. I’ll verify the coverage percentages and the three platform smoke runs on GitHub.

#### Codex update

The first coverage run showed that Tarpaulin included files from other crates in both totals. The per-file counts put both libraries above 90%. I’ve scoped each report to its crate’s production code and corrected the fuzz runner’s Linux target.

#### Codex update

Tarpaulin confirmed 100% line coverage for `envsync-config` and 93.35% for `envsync-core`. Both fuzz targets passed. The final macOS and Windows jobs are still running.

#### Codex

**Stage 4 is complete.** GitHub CI passed on Ubuntu, macOS, and Windows, including smoke tests against the native binaries. [CI results and binaries](https://github.com/vaibhavdond/envsync/actions/runs/46404463224)

| Crate | Tarpaulin line coverage |
|---|---:|
| `envsync-config` | **100%** (54/54) |
| `envsync-core` | **93.35%** (323/346) |

Both crates passed the 90% threshold. The README now has a coverage badge, and CI publishes JSON and HTML reports. [Coverage reports](https://github.com/vaibhavdond/envsync/actions/runs/46404463108)

Added property tests for semver ranges, prereleases, build metadata, and invalid input. Both fuzz targets completed 10,000 runs each without crashes. Smoke tests verified clean and drifted checks, dry-run previews, cancellation and confirmed apply using a mock Docker CLI, JSON Schema validity, and config initialization. I also verified that `q` closes the dashboard in a Windows terminal.

Pushed both `[test]` commits to `master`. The working tree is clean. [Final commit](https://github.com/vaibhavdond/envsync/commit/9840d14a4d92038bed71a78c6036617df31c75c1)

### Fuzz target follow-up

#### User

Fix the fuzz build failure on ubuntu-latest.\
\
\*\*Error:\*\* Fuzz target compiles for \`x86_64-unknown-linux-musl\` with AddressSanitizer, but ASAN is incompatible with musl's static libc.\
\
\*\*Fix required:\*\*\
1\. Change fuzz targets to build for \`x86_64-unknown-linux-gnu\` (not musl)\
2\. Update \`fuzz/Cargo.toml\` and fuzz targets to use gnu target\
3\. Update \`.github/workflows/ci.yml\` fuzz step to use correct target\
\
\*\*Files to check/update:\*\*\
\- \`fuzz/Cargo.toml\` - target specification\
\- \`fuzz/fuzz_targets/\` - fuzz target definitions\
\- \`.github/workflows/ci.yml\` - fuzz step commands\
\
\*\*Verify:\*\* Push fix → CI green on ubuntu-latest fuzz step.

#### Codex update

I’ll check the fuzz configuration and the latest GitHub run to see whether the musl failure is still reproducible.

#### Codex

The fix is already on `master` in commit `9840d14`. Both fuzz commands in `.github/workflows/ci.yml` explicitly target `x86_64-unknown-linux-gnu`. Cargo selects the target at invocation, so `fuzz/Cargo.toml` and the Rust fuzz targets can stay platform-independent. [Fix commit](https://github.com/vaibhavdond/envsync/commit/9840d14a4d92038bed71a78c6036617df31c75c1)

I verified that the `ubuntu-latest` fuzz job passed. Both targets completed 10,000 runs without crashes. The working tree is clean. [Passing fuzz job](https://github.com/vaibhavdond/envsync/actions/runs/46404463224/job/141799066854)
