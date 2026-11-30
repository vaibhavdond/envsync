"""Exercise the built EnvSync binary with disposable project fixtures."""

import errno
import json
import os
from pathlib import Path
import select
import subprocess
import sys
import tempfile
import time
import tomllib

from jsonschema import Draft202012Validator


def dashboard(binary, fixture, root):
    if os.name == "nt":
        print("Dashboard on Windows requires a console; covered by local interactive smoke.")
        return

    import pty
    import struct
    import termios
    import fcntl

    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 100, 0, 0))
    output = bytearray()
    with subprocess.Popen(
        [binary, "dashboard", "--config", fixture],
        cwd=root,
        env={**os.environ, "TERM": "xterm-256color"},
        stdin=slave,
        stdout=slave,
        stderr=slave,
    ) as process:
        os.close(slave)
        try:
            deadline = time.monotonic() + 15
            while time.monotonic() < deadline and b"quit" not in output:
                if select.select([master], [], [], 0.2)[0]:
                    try:
                        output.extend(os.read(master, 8192))
                    except OSError as error:
                        if error.errno != errno.EIO:
                            raise
                        break
            assert b"quit" in output and b"Drift" in output, output
            os.write(master, b"q")
            assert process.wait(timeout=5) == 0
        finally:
            if process.poll() is None:
                process.kill()
            os.close(master)


def main():
    suffix = ".exe" if os.name == "nt" else ""
    binary = Path(sys.argv[1] + suffix).resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="envsync-smoke-") as temporary:
        root = Path(temporary)
        environment = os.environ.copy()
        environment.pop("ENVSYNC_SMOKE_REQUIRED", None)

        def run(*args, expected=0, answer=None):
            result = subprocess.run(
                [binary, *args],
                cwd=root,
                env=environment,
                input=answer,
                text=True,
                capture_output=True,
                timeout=30,
            )
            assert result.returncode == expected, (args, result)
            return result.stdout

        clean = root / "clean.toml"
        clean.write_text("", encoding="utf-8")
        drift = root / "drift.toml"
        drift.write_text('[env_vars]\nrequired = ["ENVSYNC_SMOKE_REQUIRED"]\n', encoding="utf-8")
        assert not json.loads(run("check", "--config", clean, "--format", "json"))["entries"]
        drift_result = json.loads(run("check", "--config", drift, "--format", "json", expected=1))
        assert drift_result["entries"][0]["key"] == "ENVSYNC_SMOKE_REQUIRED"

        schema = json.loads(run("schema"))
        Draft202012Validator.check_schema(schema)
        run("init")
        initialized = tomllib.loads((root / "envsync.toml").read_text(encoding="utf-8"))
        Draft202012Validator(schema).validate(initialized)
        assert initialized["versions"]["node"] == "22.12.0"

        fixture = root / "service.toml"
        fixture.write_text('[services]\nredis = { image = "redis:7-alpine", port = 6379 }\n', encoding="utf-8")
        mock = Path(__file__).with_name("mock_docker.rs")
        subprocess.run(["rustc", "--crate-name", "mock_docker", mock, "-o", root / f"docker{suffix}"], check=True)
        marker = root / "started"
        environment["ENVSYNC_SMOKE_MARKER"] = str(marker)
        environment["PATH"] = str(root) + os.pathsep + environment["PATH"]

        preview = run("apply", "--config", fixture, "--dry-run")
        assert "#!/bin/sh" in preview and "# PowerShell" in preview
        assert "'--name=redis'" in preview and "'--publish=127.0.0.1:6379:6379'" in preview
        assert not marker.exists()
        run("apply", "--config", fixture, expected=1, answer="n\n")
        assert not marker.exists()
        run("apply", "--config", fixture, answer="y\n")
        assert marker.read_text(encoding="utf-8") == "started"
        run("check", "--config", fixture)
        dashboard(binary, drift, root)
        print("EnvSync binary smoke tests passed.")


if __name__ == "__main__":
    main()
