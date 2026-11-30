# envsync doctor

Print the EnvSync version and the current status of self-diagnostics.

## Examples

```sh
envsync doctor
```

Self-diagnostics are a placeholder in version 0.1.0. Use `envsync check --verbose` for project drift diagnostics.

## CLI help

```text
Show EnvSync self-diagnostics

Usage: envsync doctor [OPTIONS]

Options:
      --config <CONFIG>  [default: envsync.toml]
      --verbose
      --color <COLOR>    [possible values: auto, always, never]
      --format <FORMAT>  [possible values: human, json, sarif]
  -h, --help             Print help
```

[CLI reference](../cli-reference.md)
