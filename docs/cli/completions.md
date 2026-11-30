# envsync completions

Write a completion script for the selected shell to stdout. Add the generated script to your shell’s usual completion location or load it for the current session.

## Examples

```bash
envsync completions bash > envsync.bash
source ./envsync.bash
envsync completions powershell
```

The help output lists all supported shell names.

## CLI help

```text
Generate completions for a shell

Usage: envsync completions [OPTIONS] <SHELL>

Arguments:
  <SHELL>  [possible values: bash, elvish, fish, powershell, zsh]

Options:
      --config <CONFIG>  [default: envsync.toml]
      --verbose
      --color <COLOR>    [possible values: auto, always, never]
      --format <FORMAT>  [possible values: human, json, sarif]
  -h, --help             Print help
```

[CLI reference](../cli-reference.md)
