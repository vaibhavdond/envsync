# Stage 7: SHIP — Evidence Log

## Summary

- Released v0.1.0 with binaries for Linux x86-64, Apple Silicon macOS, and Windows x86-64.
- The tagged release workflow built, tested, and packaged the binaries, signed the checksum manifest, and published the release assets.
- The release includes `sha256sums.txt` and the Sigstore verification bundle `sha256sums.txt.sigstore.json`.
- Verified the hashes of all four payloads, including the three binary archives and the VSIX.

## Installers Published

- Homebrew formula published to `vaibhavdond/homebrew-tap`. Run `brew tap vaibhavdond/tap` before `brew install envsync`. [Formula](https://github.com/vaibhavdond/homebrew-tap/blob/main/Formula/envsync.rb)
- Scoop manifest published to `vaibhavdond/scoop-bucket`. Run `scoop bucket add envsync https://github.com/vaibhavdond/scoop-bucket` before `scoop install envsync`. [Manifest](https://github.com/vaibhavdond/scoop-bucket/blob/main/bucket/envsync.json)
- At the v0.1.0 release, crates.io publication was pending and the optional npm wrapper was deferred. The follow-up commits below prepare both channels for the next tag.

## Verification

- Downloaded the release, matched all four payload hashes against the checksum manifest, and ran the downloaded Windows binary. It reported version `0.1.0`.
- Checked the Homebrew and Scoop manifest hashes against the release. Package-manager installation remains untested.
- [Release](https://github.com/vaibhavdond/envsync/releases/tag/v0.1.0)
- [Release workflow run](https://github.com/vaibhavdond/envsync/actions/runs/46415402728)

## Commit

- `1735d53` — `[ship] Document release installers and version workspace dependencies`. [Commit](https://github.com/vaibhavdond/envsync/commit/1735d53)

## Additional Commits (post v0.1.0)

- `2841c91` — `[ship] Enable crates.io publish`. Added MIT licensing, set `publish = true` for all four crates, added registry metadata, and wired Cargo publishing into the tagged release workflow. The CLI crate publishes as `vaibhavdond-envsync`. The executable remains `envsync`. [Commit](https://github.com/vaibhavdond/envsync/commit/2841c91)
- `1589cb7` — `[ship] Add @envsync/cli npm wrapper`. Added the `npm/` package, a postinstall download verified with SHA-256, and a tagged npm publish job that syncs the version from Cargo. [Commit](https://github.com/vaibhavdond/envsync/commit/1589cb7)

## Install Methods Now Available

- ✅ Binary via GitHub Releases
- ✅ Homebrew via the EnvSync tap
- ✅ Scoop via the EnvSync bucket
- ✅ **Cargo (crates.io)** publishing configured for the next tag with `CARGO_REGISTRY_TOKEN`
- ✅ **npm (@envsync/cli)** publishing configured for the next tag with `NPM_TOKEN`

## v0.1.1 release verification

- GitHub published v0.1.1 with all three native archives, the VS Code package, and signed checksums. [Release](https://github.com/vaibhavdond/envsync/releases/tag/v0.1.1)
- Crates.io rejected publication because the publishing account's email address needs verification. No workspace crate was listed at version 0.1.1 when checked. [Cargo job](https://github.com/vaibhavdond/envsync/actions/runs/46426350946/job/141883240879)
- The npm publish job failed. The public `@envsync/cli` package belongs to a separate repository and already has a higher version. Registry installation instructions for this project are pending a package name. [npm job](https://github.com/vaibhavdond/envsync/actions/runs/46426350946/job/141883240965)
- After the account email was verified, the Cargo retry passed. Verified v0.1.1 is listed for `vaibhavdond-envsync`, `envsync-config`, `envsync-core`, and `envsync-action`. [Cargo retry](https://github.com/vaibhavdond/envsync/actions/runs/46426350946/job/141886460605)
- The maintainer selected `@envsync/envsync-cli`. The renamed package passed the release-binary smoke test. npm rejected publication with HTTP 403 and requires interactive two-factor authentication or a granular publishing token with Bypass 2FA enabled. [npm retry](https://github.com/vaibhavdond/envsync/actions/runs/46430255921/job/141887803831)
- With an updated token, npm returned HTTP 404 on the package upload. Registry publication of `@envsync/envsync-cli` remains pending. [npm retry with updated token](https://github.com/vaibhavdond/envsync/actions/runs/46430966278/job/141890322231)
- After the maintainer granted scope access, npm still returned HTTP 404 on upload. [Scope permission retry](https://github.com/vaibhavdond/envsync/actions/runs/46431306405/job/141891520046)
- Updated the Homebrew and Scoop installers to use the v0.1.1 binaries and their release checksums. [Homebrew update](https://github.com/vaibhavdond/homebrew-tap/commit/ab820c09cb08bc8bbd44138f9386e43aef415f34) · [Scoop update](https://github.com/vaibhavdond/scoop-bucket/commit/69c917c43dfdc2498b03db7a57c01f639f6330a0)

## Conversation

### User

Stage 7 — SHIP: Release Workflow + Installers\
\
\### 1. Release Workflow (\`.github/workflows/release.yml\`)\
\- Trigger: push tag \`v\*\`\
\- Matrix: ubuntu-latest, macos-latest, windows-latest\
\- Steps: build → test → package → sign → upload artifacts\
\- Generate: \`envsync-\<version>-\<target>.tar.gz\` / \`.zip\`\
\- Attach to GitHub Release with auto-generated changelog\
\
\### 2. Homebrew Formula\
\- \`Formula/envsync.rb\` in homebrew-tap repo (or submit to homebrew-core)\
\- \`brew install envsync\`\
\
\### 3. Scoop Manifest\
\- \`bucket/envsync.json\` in scoop bucket\
\- \`scoop install envsync\`\
\
\### 4. npm Package (optional wrapper)\
\- \`@envsync/cli\` — downloads platform binary postinstall\
\- \`npm install -g @envsync/cli\`\
\
\### 5. Cargo Publish\
\- \`cargo publish --workspace\` (crates.io)\
\
\### 6. Checksums + Signatures\
\- \`sha256sums.txt\` for all artifacts\
\- Cosign/GPG sign (optional for contest)\
\
\---\
\
All commits with "[ship]" prefix. Push when done.\
\
Let me know when complete.

### Codex update

I’ll inspect the release template and publishing setup, then build and verify the tagged release and installers.

### Codex update

The `v0.1.0` release is already live. I verified all four payload hashes and ran the downloaded Windows binary. The Homebrew tap and Scoop bucket exist but are empty, so I’ll populate them with installers pinned to those release hashes.

### Codex

**EnvSync v0.1.0 is live.** The tag workflow built, tested, and packaged binaries for Linux x86-64, Apple Silicon macOS, and Windows x86-64. It published the archives and VSIX with a Sigstore-signed checksum manifest. I downloaded the release, matched all four payload hashes, and ran the released Windows binary. [Release](https://github.com/vaibhavdond/envsync/releases/tag/v0.1.0) · [Release workflow run](https://github.com/vaibhavdond/envsync/actions/runs/46415402728)

Published the [Homebrew formula](https://github.com/vaibhavdond/homebrew-tap/blob/main/Formula/envsync.rb) and [Scoop manifest](https://github.com/vaibhavdond/scoop-bucket/blob/main/bucket/envsync.json). I verified their hashes against the release. The package-manager install commands remain untested.

Crates.io publication is pending. Cargo’s dry run found all four crates marked `publish = false`, no publishing credentials were available, and the project license is unspecified. The optional npm wrapper was skipped.

Pushed the installer docs and versioned workspace dependencies in `[ship]` commit `1735d53`. The working tree is clean.

## v0.1.1 contest release

- Tagged commit `15575c4` bumps the workspace, npm wrapper, and VS Code extension to 0.1.1.
- The release workflow passed packaging, tests, and binary smoke checks on Linux x86-64, Apple Silicon macOS, and Windows x86-64. [Release run](https://github.com/vaibhavdond/envsync/actions/runs/46426350946)
- Cargo and npm publication require their respective GitHub Actions credentials. The Evidence Pack verification record captures the job outcomes.
