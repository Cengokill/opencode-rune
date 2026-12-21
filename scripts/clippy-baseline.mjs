// Cengokill's fork: clippy without the official app's own diagnostics. The official code isn't
// clean, and cleaning it here would conflict with every sync, so `clippy-baseline.txt` holds how
// many each file has and a file may only go down.
//
//   node scripts/clippy-baseline.mjs            fails when a file has more than its count
//   node scripts/clippy-baseline.mjs --update   writes the counts (after a sync with the official app)
//   node scripts/clippy-baseline.mjs --json f   also writes every diagnostic to `f`

import { spawn } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const file = join(root, "scripts", "clippy-baseline.txt");
const args = process.argv.slice(2);
const update = args.includes("--update");
const jsonOut = args.includes("--json") ? args[args.indexOf("--json") + 1] : null;

const cargo = spawn("cargo", ["clippy", "--locked", "--workspace", "--all-targets", "--message-format=json"], {
  cwd: root,
  stdio: ["ignore", "pipe", "inherit"],
});
const exit = new Promise((resolve) => cargo.on("close", resolve));

// The library and its tests report the same diagnostic twice: one entry per place and lint.
const found = new Map();
let errors = 0;
for await (const line of createInterface({ input: cargo.stdout })) {
  if (!line.startsWith("{")) continue;
  const { reason, message } = JSON.parse(line);
  if (reason !== "compiler-message" || !["warning", "error"].includes(message.level)) continue;
  const span = message.spans.find((s) => s.is_primary);
  if (!span) continue;
  if (message.level === "error") {
    errors++;
    console.error(message.rendered);
  }
  let path = span.file_name.replace(/\\/g, "/");
  if (/^([a-z]:)?\//i.test(path)) path = relative(root, path).replace(/\\/g, "/");
  const key = `${path}:${span.line_start}:${span.column_start}:${message.code?.code ?? message.message}`;
  found.set(key, { path, line: span.line_start, end: span.line_end, rendered: message.rendered });
}
const status = await exit;
if (status !== 0 || errors > 0) {
  console.error(`  ERROR  cargo clippy failed (${errors} error(s))`);
  process.exit(1);
}

const byFile = new Map();
for (const d of found.values()) byFile.set(d.path, [...(byFile.get(d.path) ?? []), d]);
if (jsonOut) writeFileSync(jsonOut, JSON.stringify([...found.values()], null, 1));

const HEADER = "# <path> <count>: clippy diagnostics of the official app's code. Counts only go down.\n# Refresh with `node scripts/clippy-baseline.mjs --update`, after a sync with the official app only.\n";
if (update) {
  const rows = [...byFile].map(([path, list]) => `${path} ${list.length}`).sort();
  writeFileSync(file, `${HEADER}${rows.join("\n")}\n`);
  console.log(`clippy-baseline: wrote ${rows.length} files, ${found.size} diagnostics`);
  process.exit(0);
}

const allowed = new Map(
  (existsSync(file) ? readFileSync(file, "utf8") : "")
    .split(/\r?\n/)
    .filter((l) => l && !l.startsWith("#"))
    .map((l) => [l.slice(0, l.lastIndexOf(" ")), Number(l.slice(l.lastIndexOf(" ") + 1))]),
);
let failed = 0;
for (const [path, list] of byFile) {
  const max = allowed.get(path) ?? 0;
  if (list.length <= max) continue;
  failed++;
  for (const d of list) console.error(d.rendered);
  console.error(`  ERROR  ${path}: ${list.length} clippy diagnostic(s), ${max} allowed\n`);
}
if (failed > 0) {
  console.error(`clippy-baseline: ${failed} file(s) above their count`);
  process.exit(1);
}
console.log(`clippy-baseline: ok (${found.size} diagnostics, none new)`);
