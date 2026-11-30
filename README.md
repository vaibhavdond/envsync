# EnvSync

[![Coverage](https://github.com/vaibhavdond/envsync/actions/workflows/coverage.yml/badge.svg)](https://github.com/vaibhavdond/envsync/actions/workflows/coverage.yml)

EnvSync checks your local development environment against a repository’s `envsync.toml`. It reports drift, previews fix scripts, and can gate CI on the same checks.

## Test coverage

The Coverage workflow measures production line coverage with Cargo Tarpaulin and requires at least 90% in each of `envsync-config` and `envsync-core`. Each run publishes JSON and HTML reports as the `tarpaulin-coverage` artifact.
