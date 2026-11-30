# @envsync/cli

This repository’s npm wrapper is awaiting registry publication. The name `@envsync/cli` is registered to a separate project.

Requires Node.js 22 or newer, `tar` on PATH, and access to the project's GitHub Releases. Windows uses the system `tar.exe` with ZIP support. Supported platforms are x86-64 Linux (GNU libc), Apple Silicon macOS, and x86-64 Windows.

The postinstall script downloads the archive matching the package version, verifies its SHA-256 against the release manifest, and extracts only the EnvSync executable. The `envsync` launcher forwards arguments and exit status to that executable.

[EnvSync documentation](https://github.com/vaibhavdond/envsync) · [Release archives](https://github.com/vaibhavdond/envsync/releases)
