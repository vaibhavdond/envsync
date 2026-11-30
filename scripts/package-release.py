"""Package the native EnvSync binary for a version tag."""

import json
import os
from pathlib import Path
import sys
import tarfile
import tomllib
import zipfile


def main():
    with Path("Cargo.toml").open("rb") as manifest:
        version = tomllib.load(manifest)["workspace"]["package"]["version"]
    tag = os.environ.get("ENVSYNC_RELEASE_TAG", os.environ.get("GITHUB_REF_NAME"))
    if tag != f"v{version}":
        raise SystemExit(f"Tag {tag!r} must match workspace version v{version}")
    if sys.argv[1:] == ["--check-tag"]:
        return
    if sys.argv[1:] == ["--sync-npm-version"]:
        path = Path("npm/package.json")
        package = json.loads(path.read_text(encoding="utf-8"))
        if package["version"] != version:
            package["version"] = version
            path.write_text(json.dumps(package, indent=2) + "\n", encoding="utf-8")
        return

    target = os.environ["TARGET"]
    binary = os.environ["BINARY"]
    executable = Path("target") / target / "release" / binary
    readme = Path("README.md")
    changelog = Path("CHANGELOG.md")
    files = [executable, readme, changelog, Path("LICENSE")]
    dist = Path("dist")
    dist.mkdir(exist_ok=True)
    stem = dist / f"envsync-{version}-{target}"

    if target.endswith("-windows-msvc"):
        with zipfile.ZipFile(f"{stem}.zip", "w", zipfile.ZIP_DEFLATED) as archive:
            for file in files:
                archive.write(file, file.name)
    else:
        with tarfile.open(f"{stem}.tar.gz", "w:gz") as archive:
            for file in files:
                archive.add(file, arcname=file.name, recursive=False)


if __name__ == "__main__":
    main()
