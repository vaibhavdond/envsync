# EnvSync Stage 2 — Plan

## User

Stage 2 — PLAN. Create SPEC.md with the EnvSync specification:\
\
1\. Vision: Single CLI (envsync.toml → check drift → apply fixes → gate CI)\
\
2\. Config schema — use this exact TOML:\
\`\`\`toml\
[versions]\
node = "22.12.0"\
python = "3.13.0"\
go = "1.23.1"\
rust = "1.82.0"\
\
[tools]\
docker = ">=27.0"\
kubectl = ">=1.30"\
\
[env_vars]\
required = ["DATABASE_URL", "REDIS_URL"]\
optional = ["LOG_LEVEL"]\
[env_vars.defaults]\
LOG_LEVEL = "info"\
\
[services]\
postgres = { image = "postgres:16", port = 5432 }\
redis = { image = "redis:7-alpine", port = 6379 }\
\
[hooks]\
pre_commit = true\
ci_gate = true\
\
3\. Architecture: 4 crates (config, core, cli, action)\
4\. Detector priority for Node (8 sources: .nvmrc → .node-version → .tool-versions → mise.toml → volta → fnm → nvm → asdf)\
5\. 4-week plan: Week 1 config+Node+check+CI, Week 2 all detectors+diff+apply, Week 3 Action+installers+docs+TUI, Week 4 polish+evidence+release\
6\. Risks: cross-platform scripts, detector edge cases, evidence pack\
\
Commit with "[plan]" prefix and push.

## Codex update

I’ll check the repository, then write `SPEC.md`, verify it against your six requirements, and push the Stage 2 commit.

## Codex

Created [SPEC.md](C:/Users/Vaibhav/Downloads/GFGCodex/SPEC.md) with all six requested sections. Verified that the TOML matches your example exactly and that the eight Node detector sources appear in the requested order.

The spec uses `node --version` to verify the active runtime and the prioritized sources to guide diagnostics and fixes. It also defines exit codes for a clean check, drift, and an incomplete check.

Pushed `0f2ed4e` (`[plan] Define EnvSync specification`) to `master`. The working tree is clean. [View the spec on GitHub](https://github.com/vaibhavdond/envsync/blob/0f2ed4e3c8f068dc822dc21013d45319c199f144/SPEC.md)

## User

Save the Codex conversation log to codex-logs/2-plan.md, then commit with message "[plan] Add Codex conversation log for Evidence Pack" and push to GitHub.

## Codex update

I’ll save the Stage 2 prompts and replies, then commit the transcript and verify the push.

