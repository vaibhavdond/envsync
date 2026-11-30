# EnvSync contest submission checklist

- [ ] Confirm all eight logs are present in [codex-logs](../codex-logs/), from Understand through Automate.
- [ ] Confirm CI and Coverage passed for the submission commit and the tag’s GitHub Release publication job passed. Review the registry job outcomes separately.
- [ ] Confirm the [release](https://github.com/vaibhavdond/envsync/releases), [Homebrew tap](https://github.com/vaibhavdond/homebrew-tap), and [Scoop bucket](https://github.com/vaibhavdond/scoop-bucket) are public and linked.
- [ ] Generate `evidence-pack.zip` and verify that it contains stage logs, CI links, coverage, dependency audit output, and release payloads.
- [ ] Submit the public repository URL, runnable release URL, and evidence ZIP to the contest.

## Generate the evidence pack

Authenticate GitHub CLI, install Python 3.10 or newer, and run the script from a Bash shell after the submission commit’s CI and Coverage runs pass.

```sh
bash scripts/generate-evidence-pack.sh
```

The generator uses the checkout’s HEAD by default. Use `--sha` to select another CI commit and `--output` to choose a ZIP path. It pulls the audit job log and coverage reports from the selected successful runs and checks release payloads against the checksum manifest. The release workflow verifies the manifest’s Sigstore signature before publishing.
