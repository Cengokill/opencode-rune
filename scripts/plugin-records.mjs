// Cengokill's fork: refreshes the prebaked plugin records after a change under `plugins/`, which
// `scripts/guardrails/tables-check.mjs` otherwise reports as drift.
//
//   node scripts/plugin-records.mjs
//       the change touches no contribution (a translation, a drawing): new hashes only.
//   node scripts/plugin-records.mjs <opencode.sqlite> <plugin>...
//       the plugin registers other commands, pages, dialogs or signals: takes its record from the
//       data folder of a build of this tree that ran once with `--language en --plugins-eager`.

import { spawnSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const files = {
  native: join(root, "apps/desktop/src/plugin_host/runtime/prebaked_en.json"),
  web: join(root, "apps/desktop/assets/web-plugin-records-en.json"),
};
const read = (f) => JSON.parse(readFileSync(f, "utf8"));
const write = (f, value) => {
  const end = readFileSync(f, "utf8").endsWith("\n") ? "\n" : "";
  writeFileSync(f, JSON.stringify(value) + end);
};

const [database, ...plugins] = process.argv.slice(2);
if (database) {
  const { DatabaseSync } = await import("node:sqlite");
  const db = new DatabaseSync(database, { readOnly: true });
  let live = null;
  for (const { name } of db.prepare("select name from sqlite_master where type = 'table'").all()) {
    for (const row of db.prepare(`select * from "${name}"`).all()) {
      const cells = Object.values(row).map((v) => (v instanceof Uint8Array ? Buffer.from(v).toString("utf8") : v));
      if (cells.includes("plugins.contributions")) live = JSON.parse(cells.find((v) => typeof v === "string" && v.startsWith("{")));
    }
  }
  if (!live) throw new Error(`${database} holds no plugin records`);
  for (const f of Object.values(files)) {
    const data = read(f);
    for (const id of plugins) {
      if (!live.plugins[id]) throw new Error(`no record of "${id}" in ${database}`);
      if (data.plugins[id]) data.plugins[id] = live.plugins[id];
    }
    write(f, data);
  }
}

const check = spawnSync("node", [join(root, "scripts/guardrails/tables-check.mjs")], { cwd: root, encoding: "utf8", maxBuffer: 1 << 28 });
const data = { native: read(files.native), web: read(files.web) };
let refreshed = 0;
for (const [, id, side, hash] of `${check.stdout}${check.stderr}`.matchAll(/plugin "([\w-]+)" (native|web) hash is "[^"]*", expected (\w+)/g)) {
  data[side].plugins[id].hash = hash;
  refreshed++;
}
for (const side of Object.keys(files)) write(files[side], data[side]);
console.log(`plugin-records: ${refreshed} hash(es) refreshed`);
