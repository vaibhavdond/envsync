# EnvSync contributor instructions

- Read [SPEC.md](SPEC.md) and the relevant [architecture decisions](docs/adr/) before changing behavior.
- Keep filesystem and process probes in the detection layer. Keep drift comparison deterministic and redact environment variable values in reports.
- Preserve the apply preview and affirmative confirmation. Use disposable fixtures for tests that exercise service changes.
- Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and `cargo test --workspace --locked` before shipping Rust changes.
- Regenerate `schemas/envsync.schema.json` with `envsync schema` when configuration changes. Update CLI guides when command help changes.
- Use the stage prefixes and evidence logs in [codex-logs/](codex-logs/) for contest work.
- When renaming a required GitHub Actions job, update the matching branch protection check so Dependabot updates remain gated.
