# envsync schema

Print the JSON Schema generated from the Rust `EnvSpec` model.

## Examples

```sh
envsync schema > envsync.schema.json
```

The repository also contains a generated copy. [EnvSync JSON Schema](../../schemas/envsync.schema.json)

## CLI help

```text
Print the configuration JSON Schema

Usage: envsync schema [OPTIONS]

Options:
      --config <CONFIG>  [default: envsync.toml]
      --verbose
      --color <COLOR>    [possible values: auto, always, never]
      --format <FORMAT>  [possible values: human, json, sarif]
  -h, --help             Print help
```

[CLI reference](../cli-reference.md)
