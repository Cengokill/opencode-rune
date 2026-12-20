#!/usr/bin/env node
// Writes offline/windows-x64/: the built app and its OpenCode server, for a machine without network
// (scripts/offline.ps1 puts them together again and starts the app).
//
// Usage: node scripts/offline-pack.mjs --stage <folder written by package.ps1 -StageOnly>
//
// Each archive is cut into parts GitHub accepts (it refuses 100 MB files and warns above 50 MB).
// SHA256SUMS lists the whole archives. The server is npm's own tarball, so its npm checksum holds.

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const PART = 45 * 1024 * 1024;
const PACKAGE = "@opencode/cli-windows-x64-baseline";
const root = dirname(dirname(fileURLToPath(import.meta.url)));
const out = join(root, "offline", "windows-x64");

const stageArg = process.argv[process.argv.indexOf("--stage") + 1];
if (!process.argv.includes("--stage") || !stageArg || !existsSync(join(stageArg, "opencode-desktop.exe"))) {
  console.error("Usage: offline-pack.mjs --stage <folder holding opencode-desktop.exe>");
  process.exit(2);
}
const stage = resolve(stageArg);
const git = (...args) => execFileSync("git", args, { cwd: root, encoding: "utf8" }).trim();

async function get(url) {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`HTTP ${res.status} for ${url}`);
  return res;
}

async function serverArchive(version) {
  const meta = await (await get(`https://registry.npmjs.org/${PACKAGE}/${version}`)).json();
  const bytes = Buffer.from(await (await get(meta.dist.tarball)).arrayBuffer());
  const actual = `sha512-${createHash("sha512").update(bytes).digest("base64")}`;
  if (actual !== meta.dist.integrity) throw new Error(`npm checksum mismatch for ${PACKAGE}@${version}`);
  return bytes;
}

/** The app's folder without its server, which has an archive of its own. */
function appArchive() {
  const work = mkdtempSync(join(tmpdir(), "opencode-offline-"));
  try {
    const path = join(work, "app.tar.gz");
    const tar = process.platform === "win32" ? join(process.env.SystemRoot || "C:\\Windows", "System32", "tar.exe") : "tar";
    const options = ["--options", "gzip:compression-level=9"];
    execFileSync(tar, ["-czf", path, ...options, "--exclude", "opencode-cli*", "-C", stage, "."], { stdio: "inherit" });
    return readFileSync(path);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

function write(name, bytes) {
  for (let i = 0; i * PART < bytes.length; i++) {
    writeFileSync(join(out, `${name}.${String(i + 1).padStart(3, "0")}`), bytes.subarray(i * PART, (i + 1) * PART));
  }
  console.error(`offline-pack: ${name} (${(bytes.length / 1024 / 1024).toFixed(1)} MB)`);
  return `${createHash("sha256").update(bytes).digest("hex")}  ${name}\n`;
}

const serverVersion = readFileSync(join(root, "scripts", "opencode-cli.version"), "utf8").trim();
const server = await serverArchive(serverVersion);
const app = appArchive();
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
writeFileSync(join(out, "SHA256SUMS"), write("app.tar.gz", app) + write("server.tgz", server));
writeFileSync(join(out, "server.version"), `${serverVersion}\n`);
writeFileSync(join(out, "app.commit"), `${git("rev-parse", "HEAD")}\n`);
