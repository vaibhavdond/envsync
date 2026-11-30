"use strict";

const { spawnSync } = require("node:child_process");
const { createHash } = require("node:crypto");
const fs = require("node:fs/promises");
const path = require("node:path");
const { version } = require("./package.json");

const targets = {
  "linux-x64": "x86_64-unknown-linux-gnu",
  "darwin-arm64": "aarch64-apple-darwin",
  "win32-x64": "x86_64-pc-windows-msvc",
};

async function download(url, limit) {
  const response = await fetch(url, { signal: AbortSignal.timeout(60000) });
  if (!response.ok || !response.body) {
    throw new Error(`Download failed (HTTP ${response.status}) for ${url}`);
  }
  const chunks = [];
  let size = 0;
  for await (const chunk of response.body) {
    size += chunk.length;
    if (size > limit) {
      throw new Error(`Download exceeded ${limit} bytes for ${url}`);
    }
    chunks.push(chunk);
  }
  return Buffer.concat(chunks, size);
}

async function install() {
  const platform = `${process.platform}-${process.arch}`;
  const target = targets[platform];
  if (!target) {
    throw new Error(`Unsupported platform ${platform}. Supported: ${Object.keys(targets).join(", ")}.`);
  }
  const windows = process.platform === "win32";
  const binary = windows ? "envsync.exe" : "envsync";
  const asset = `envsync-${version}-${target}.${windows ? "zip" : "tar.gz"}`;
  const release = `https://github.com/vaibhavdond/envsync/releases/download/${encodeURIComponent(`v${version}`)}`;
  const manifest = await download(`${release}/sha256sums.txt`, 64 * 1024);
  const matches = manifest.toString("utf8").split(/\r?\n/)
    .map((line) => /^([0-9a-f]{64}) [ *]([^\r\n]+)$/.exec(line))
    .filter((entry) => entry && entry[2] === asset);
  if (matches.length !== 1) {
    throw new Error(`Expected one SHA-256 checksum for ${asset}.`);
  }
  const archive = await download(`${release}/${encodeURIComponent(asset)}`, 32 * 1024 * 1024);
  if (createHash("sha256").update(archive).digest("hex") !== matches[0][1]) {
    throw new Error(`SHA-256 mismatch for ${asset}.`);
  }

  const vendor = path.join(__dirname, "vendor");
  await fs.mkdir(vendor, { recursive: true });
  const temporary = await fs.mkdtemp(path.join(vendor, ".install-"));
  try {
    const archivePath = path.join(temporary, asset);
    await fs.writeFile(archivePath, archive);
    // Read the one expected member to stdout so archive paths cannot write files.
    const env = { ...process.env };
    delete env.TAR_OPTIONS;
    const extracted = spawnSync("tar", ["-xOf", archivePath, "--", binary], {
      env,
      maxBuffer: 64 * 1024 * 1024,
      windowsHide: true,
    });
    if (extracted.error) throw extracted.error;
    if (extracted.status !== 0 || !extracted.stdout.length) {
      throw new Error(`Could not read ${binary} from ${asset}: ${extracted.stderr.toString().trim()}`);
    }
    const stagedBinary = path.join(temporary, binary);
    await fs.writeFile(stagedBinary, extracted.stdout, { mode: 0o755 });
    await fs.rename(stagedBinary, path.join(vendor, binary));
  } finally {
    await fs.rm(temporary, { recursive: true, force: true });
  }
}

install().catch((error) => {
  console.error(`EnvSync installation failed: ${error.message}`);
  process.exitCode = 1;
});
