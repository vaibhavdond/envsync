# EnvSync TOML for VS Code

This extension associates the [EnvSync configuration schema](https://github.com/vaibhavdond/envsync/blob/master/schemas/envsync.schema.json) with `envsync.toml` and `.envsync.toml`. The [Tombi dependency](https://marketplace.visualstudio.com/items?itemName=tombi-toml.tombi) supplies TOML highlighting, validation, completion, and schema hover.

## Install

Download [envsync-toml-0.1.0.vsix](https://github.com/vaibhavdond/envsync/raw/refs/heads/master/editor/vscode/envsync-toml-0.1.0.vsix). In VS Code, run **Extensions: Install from VSIX** and select the downloaded file. Open an EnvSync config and hover over a key such as `versions` or `port`.

The schema association fetches the current schema from GitHub. To use a local schema for a particular file, add a `#:schema` comment pointing to your copy of the JSON Schema.

## Package from source

From this directory, run the VS Code extension packaging tool.

```sh
npx --yes @vscode/vsce package --no-dependencies --skip-license
```
