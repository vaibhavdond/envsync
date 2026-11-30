# envsync dashboard

Open a snapshot of drift in a terminal table. Use the arrow keys to scroll and `q` or Escape to quit.

## Examples

```sh
envsync dashboard
envsync dashboard --config envsync.local.toml
```

The dashboard requires an interactive terminal. Use `check --format json` for scripts and CI.

## CLI help

```text
Show environment drift in an interactive table

Usage: envsync dashboard [OPTIONS]

Options:
      --config <CONFIG>  [default: envsync.toml]
      --verbose
      --color <COLOR>    [possible values: auto, always, never]
      --format <FORMAT>  [possible values: human, json, sarif]
  -h, --help             Print help
```

[CLI reference](../cli-reference.md)
