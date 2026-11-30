# EnvSync CLI reference

See the [installation guide](../README.md#install) for Cargo, npm, and standalone binaries. All install methods expose the same `envsync` command.

The reference below comes from `envsync --help`. The executable name is shown without the Windows `.exe` suffix.

```text
Check and repair development environment drift

Usage: envsync [OPTIONS] <COMMAND>

Commands:
  check        Compare the declared and observed environments
  apply        Preview or apply supported fixes
  init         Write an example envsync.toml
  doctor       Show EnvSync self-diagnostics
  dashboard    Show environment drift in an interactive table
  completions  Generate completions for a shell
  schema       Print the configuration JSON Schema
  help         Print this message or the help of the given subcommand(s)

Options:
      --config <CONFIG>  [default: envsync.toml]
      --verbose
      --color <COLOR>    [possible values: auto, always, never]
      --format <FORMAT>  [possible values: human, json, sarif]
  -h, --help             Print help
  -V, --version          Print version
```

## Command guides

- [`check`](cli/check.md)
- [`apply`](cli/apply.md)
- [`init`](cli/init.md)
- [`doctor`](cli/doctor.md)
- [`dashboard`](cli/dashboard.md)
- [`completions`](cli/completions.md)
- [`schema`](cli/schema.md)
