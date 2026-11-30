# envsync apply

Review a fix plan with `--dry-run`. The preview prints both POSIX shell and PowerShell variants. Plain `apply` shows the POSIX plan and prompts before executing supported commands through `sh`.

## Examples

```sh
envsync apply --dry-run
envsync apply
```

The default response is No. Confirmed execution can start a matching stopped Docker container or create a supported simple service. Runtime, tool, credential, and custom service fixes may require manual work. EnvSync checks for remaining drift after execution. Windows requires a compatible `sh`, such as Git for Windows.

## CLI help

```text
Preview or apply supported fixes

Usage: envsync apply [OPTIONS]

Options:
      --config <CONFIG>  [default: envsync.toml]
      --dry-run
      --verbose
      --color <COLOR>    [possible values: auto, always, never]
      --format <FORMAT>  [possible values: human, json, sarif]
  -h, --help             Print help
```

[CLI reference](../cli-reference.md)
