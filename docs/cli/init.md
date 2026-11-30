# envsync init

Write an example config to `envsync.toml` or the path supplied with `--config`. EnvSync preserves any file already at that path.

## Examples

```sh
envsync init
envsync init --config envsync.local.toml
```

Edit the generated runtime pins, service names, and required environment variables to match your project before running `check`.

## CLI help

```text
Write an example envsync.toml

Usage: envsync init [OPTIONS]

Options:
      --config <CONFIG>  [default: envsync.toml]
      --verbose
      --color <COLOR>    [possible values: auto, always, never]
      --format <FORMAT>  [possible values: human, json, sarif]
  -h, --help             Print help
```

[CLI reference](../cli-reference.md)
