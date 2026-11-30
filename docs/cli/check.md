# envsync check

Compare the configured runtimes, tools, required variables, and Docker services with the environment visible to EnvSync. The JSON and SARIF formats emit structured findings on stdout. Verbose Node diagnostics go to stderr.

## Examples

```sh
envsync check
envsync check --config examples/envsync.toml --verbose
envsync check --format sarif > envsync.sarif
```

Exit codes are 0 for a match, 1 for drift, and 2 when a configuration or probe error prevents a complete check. In CI, use the exit code as the gate and upload the SARIF separately if you want code-scanning results.

## CLI help

```text
Compare the declared and observed environments

Usage: envsync check [OPTIONS]

Options:
      --config <CONFIG>  [default: envsync.toml]
      --verbose
      --color <COLOR>    [possible values: auto, always, never]
      --format <FORMAT>  [possible values: human, json, sarif]
  -h, --help             Print help
```

[CLI reference](../cli-reference.md)
