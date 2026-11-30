# Stage 8: AUTOMATE — Evidence Log

## Summary

- Configured weekly Dependabot updates for GitHub Actions and both Cargo workspaces.
- Added a workflow to queue Dependabot patch and minor updates for squash merge behind GitHub’s required CI and Coverage checks. It verifies Dependabot metadata and ties the merge request to the reviewed head commit.
- Added a generator that collects all eight stage logs, CI links, coverage reports, the audit log, and the published release assets. It checks the release hashes and validates the completed ZIP.
- Added repository instructions and a [contest checklist](../.github/contest-checklist.md).
- The existing Release-plz configuration remains available. Automatic version-bump pull requests were optional and were deferred.

## Verification

- Verified that GitHub auto-merge is enabled and `master` requires seven GitHub Actions checks from CI and Coverage.
- Ran the generator against the Stage 4 CI and Coverage runs and the signed `v0.1.0` release as a preflight. It produced a readable ZIP with all eight stage logs and four verified release payloads.
- The submission archive includes `verification.md` with the exact CI, Coverage, audit, and Release runs selected for it.

## Conversation

### User

Stage 8 — AUTOMATE: CI/CD Automation + Evidence Pack Generator\
\
\### 1. Dependabot (\`.github/dependabot.yml\`)\
\- Weekly updates for GitHub Actions, Cargo crates\
\- Auto-merge for patch/minor with passing CI\
\
\### 2. Release-plz (optional)\
\- Auto-changelog from conventional commits\
\- Auto-PR for version bumps\
\
\### 3. Evidence Pack Generator\
\- Script: \`scripts/generate-evidence-pack.sh\`\
\- Collects: all \`codex-logs/\*.md\`, CI run links, coverage reports, audit logs, release artifacts\
\- Output: \`evidence-pack.zip\` or \`evidence-pack.pdf\`\
\
\### 4. Contest Submission Checklist\
\- All 8 stage logs in \`codex-logs/\`\
\- CI green on all workflows\
\- Release published with installers\
\- Evidence pack generated\
\
\---\
\
All commits with "[automate]" prefix. Push when done.\
\
Let me know when complete.

### Codex update

I’ll check the repository’s CI and merge settings, then add Dependabot and build an evidence generator that verifies the required files before packaging them.

### Codex update

The generator now requires eight stage logs, successful CI and Coverage runs for the selected commit, a successful audit job, and checksum-matching release payloads. I’ll test it end to end and verify the repository’s auto-merge settings.
