"""Collect reproducible EnvSync submission evidence into one ZIP."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from zipfile import ZIP_DEFLATED, ZipFile

REPO = "vaibhavdond/envsync"
ROOT = Path(__file__).resolve().parents[1]
STAGES = ("understand", "plan", "build", "test", "review", "document", "ship", "automate")


def gh(*args, capture=True):
    return subprocess.run(
        [os.environ.get("GH", "gh"), *map(str, args), "--repo", REPO],
        cwd=ROOT,
        check=True,
        capture_output=capture,
    ).stdout


def successful_run(workflow, *filters):
    runs = json.loads(
        gh("run", "list", "--workflow", workflow, "--event", "push",
           "--status", "success", "--limit", 20, "--json",
           "databaseId,headSha,conclusion,url", *filters)
    )
    for run in runs:
        if run["conclusion"] == "success":
            return run
    raise ValueError(f"No successful {workflow} push run for {' '.join(filters)}.")


def published_release_run(tag):
    runs = json.loads(gh("run", "list", "--workflow", "release.yml", "--event", "push",
                         "--branch", tag, "--status", "completed", "--limit", 20,
                         "--json", "databaseId,url"))
    for run in runs:
        jobs = json.loads(gh("run", "view", run["databaseId"], "--json", "jobs"))["jobs"]
        if any(job["conclusion"] == "success" and any(
            step["name"] == "Publish GitHub Release" and step["conclusion"] == "success"
            for step in job["steps"]
        ) for job in jobs):
            return run, {job["name"]: job["conclusion"] for job in jobs}
    raise ValueError(f"No completed Release workflow successfully published {tag}.")


def collect_release(tag, directory):
    release = json.loads(gh("release", "view", tag, "--json", "assets,isDraft,url,tagName"))
    version = tag.removeprefix("v")
    payloads = {
        f"envsync-{version}-x86_64-unknown-linux-gnu.tar.gz",
        f"envsync-{version}-aarch64-apple-darwin.tar.gz",
        f"envsync-{version}-x86_64-pc-windows-msvc.zip",
        f"envsync-toml-{version}.vsix",
    }
    assets = payloads | {"sha256sums.txt", "sha256sums.txt.sigstore.json"}
    if release["isDraft"] or release["tagName"] != tag:
        raise ValueError(f"{tag} is not a published release.")
    if not assets.issubset({asset["name"] for asset in release["assets"]}):
        raise ValueError(f"{tag} is missing required assets.")
    patterns = [arg for name in sorted(assets) for arg in ("--pattern", name)]
    directory.mkdir()
    gh("release", "download", tag, "--dir", directory, *patterns)

    recorded = {}
    for line in (directory / "sha256sums.txt").read_text(encoding="utf-8").splitlines():
        entry = re.fullmatch(r"([0-9a-f]{64}) [ *]([a-zA-Z0-9._-]+)", line)
        if not entry or entry[2] not in payloads or entry[2] in recorded:
            raise ValueError("Unexpected entry in the release checksum manifest.")
        recorded[entry[2]] = entry[1]
    if recorded.keys() != payloads:
        raise ValueError("Release checksum manifest does not cover all payloads.")
    for filename, expected in recorded.items():
        actual = hashlib.sha256((directory / filename).read_bytes()).hexdigest()
        if actual != expected:
            raise ValueError(f"SHA-256 mismatch for {filename}.")
    return release["url"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tag", default="v0.1.1", help="Published release tag.")
    parser.add_argument("--sha", help="Full commit SHA to select CI and Coverage runs. Default is HEAD.")
    parser.add_argument("--output", type=Path, default=ROOT / "evidence-pack.zip")
    args = parser.parse_args()
    sha = args.sha or subprocess.check_output(
        ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True
    ).strip()
    if not re.fullmatch(r"[a-f0-9]{40}", sha):
        raise ValueError("Provide a full Git commit SHA.")
    if not re.fullmatch(r"v\d+\.\d+\.\d+", args.tag):
        raise ValueError("Provide a release tag in vMAJOR.MINOR.PATCH form.")

    log_dir = ROOT / "codex-logs"
    for index, stage in enumerate(STAGES, 1):
        path = log_dir / f"{index}-{stage}.md"
        if not path.is_file() or not path.stat().st_size:
            raise ValueError(f"Missing stage evidence: {path.relative_to(ROOT)}.")

    ci = successful_run("ci.yml", "--commit", sha)
    coverage = successful_run("coverage.yml", "--commit", sha)
    release_run, release_jobs = published_release_run(args.tag)
    details = json.loads(gh("run", "view", ci["databaseId"], "--json", "jobs"))
    audit_job = next(
        (job for job in details["jobs"] if job["name"] == "Dependency audit and policy"
         and job["conclusion"] == "success"),
        None,
    )
    if audit_job is None:
        raise ValueError("The selected CI run has no successful dependency audit job.")

    output = args.output.resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="envsync-evidence-", dir=output.parent) as temporary:
        root = Path(temporary)
        pack = root / "pack"
        pack.mkdir()
        (pack / "codex-logs").mkdir()
        for log in sorted(log_dir.glob("*.md")):
            shutil.copyfile(log, pack / "codex-logs" / log.name)
        for name in ("AGENTS.md", "CHANGELOG.md", "README.md", "SPEC.md"):
            shutil.copyfile(ROOT / name, pack / name)
        shutil.copytree(ROOT / "docs/cli", pack / "docs/cli")
        shutil.copyfile(ROOT / "docs/cli-reference.md", pack / "docs/cli-reference.md")
        (pack / "npm").mkdir()
        shutil.copyfile(ROOT / "npm/README.md", pack / "npm/README.md")
        shutil.copyfile(ROOT / ".github/contest-checklist.md", pack / "contest-checklist.md")

        audit = gh("run", "view", ci["databaseId"], "--job", audit_job["databaseId"], "--log")
        if not audit.strip():
            raise ValueError("GitHub returned an empty dependency audit log.")
        (pack / "dependency-audit.log").write_bytes(audit)
        report_dir = pack / "coverage"
        gh("run", "download", coverage["databaseId"], "--name", "tarpaulin-coverage", "--dir", report_dir)
        for crate in ("config", "core"):
            for extension in ("json", "html"):
                report = report_dir / crate / f"tarpaulin-report.{extension}"
                if not report.is_file() or not report.stat().st_size:
                    raise ValueError(f"Missing coverage report: {report.relative_to(pack)}.")

        release_url = collect_release(args.tag, pack / "release")
        (pack / "verification.md").write_text(
            f"# Verification\n\n"
            f"- Source commit for hosted checks: `{sha}`\n"
            f"- [CI]({ci['url']})\n"
            f"- [Coverage]({coverage['url']})\n"
            f"- [Dependency audit]({ci['url']}/job/{audit_job['databaseId']})\n"
            f"- [Release workflow]({release_run['url']})\n"
            f"- Crates.io publish job: {release_jobs.get('Publish crates.io workspace', 'unavailable')}\n"
            f"- Tagged npm publish job: {release_jobs.get('Publish npm wrapper', 'unavailable')}\n"
            f"- [Registry follow-up results](codex-logs/7-ship.md#v011-release-verification)\n"
            f"- [Published release]({release_url})\n"
            f"- [Homebrew formula](https://github.com/vaibhavdond/homebrew-tap/blob/main/Formula/envsync.rb)\n"
            f"- [Scoop manifest](https://github.com/vaibhavdond/scoop-bucket/blob/main/bucket/envsync.json)\n",
            encoding="utf-8",
        )

        staged_zip = root / "evidence.zip"
        with ZipFile(staged_zip, "w", compression=ZIP_DEFLATED) as archive:
            for file in sorted(pack.rglob("*")):
                if file.is_file():
                    archive.write(file, file.relative_to(pack).as_posix())
        with ZipFile(staged_zip) as archive:
            if archive.testzip() is not None:
                raise ValueError("The generated ZIP failed its integrity check.")
        os.replace(staged_zip, output)
    print(f"Wrote {output}")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        print(error.stderr.decode(errors="replace") if error.stderr else str(error), file=sys.stderr)
        sys.exit(1)
    except (OSError, ValueError) as error:
        print(error, file=sys.stderr)
        sys.exit(1)
