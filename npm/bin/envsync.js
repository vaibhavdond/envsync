#!/usr/bin/env node
"use strict";

const { spawnSync } = require("node:child_process");
const path = require("node:path");

const binary = path.join(__dirname, "..", "vendor", process.platform === "win32" ? "envsync.exe" : "envsync");
const result = spawnSync(binary, process.argv.slice(2), { stdio: "inherit" });

if (result.error) {
  console.error(result.error.code === "ENOENT"
    ? "EnvSync binary is missing. Run npm rebuild -g @envsync/envsync-cli with lifecycle scripts enabled."
    : `Could not start EnvSync: ${result.error.message}`);
  process.exitCode = 1;
} else if (result.signal && process.platform !== "win32") {
  process.kill(process.pid, result.signal);
} else {
  process.exitCode = result.status ?? 1;
}
