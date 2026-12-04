#!/usr/bin/env node
// Builds design/references/manifest.json from catalog.md (Phase 2.1.5).
// One entry per screenshot: { surface, state, theme, file, figma?, also? }.
// The Design Preview overlay (2.6.4) lists references from this file.
// Fails if a file in screenshots/ is missing from the catalogue, or the
// catalogue names a file that doesn't exist.
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const refs = join(root, "design/references");
const NAME = /^([a-z0-9-]+)__([a-z0-9-]+)__(light|dark)__(\d{2})\.[a-z]+$/;

// ANCHOR: parse_catalog
// Splits catalog.md into its "## <surface>" sections under "# Surfaces".
function surfaceSections(catalog) {
  const body = catalog.split(/^# Surfaces$/m)[1] ?? "";
  return body
    .split(/^## /m)
    .slice(1)
    .map((text) => ({ id: text.split("\n")[0].trim(), text }));
}

// Lines like "- `screenshots/<file>`" or "- `screenshots/<file>` (shows this surface too)".
function referencedFiles(text) {
  const found = [];
  for (const m of text.matchAll(/^- `screenshots\/([^`]+)`( \(shows this surface too\))?/gm)) {
    found.push({ file: m[1], direct: !m[2] });
  }
  return found;
}
// ANCHOR_END: parse_catalog

// Figma node for exports and crops: "Status" or "Frame part" cells naming a file.
function figmaSources(catalog) {
  const map = new Map();
  const page = catalog.match(/\| `(fig:[^`]+)` \| [^\n]*`screenshots\/([^`]+)`/);
  if (page) map.set(page[2], page[1]);
  const crops = catalog.split(/^### Surface crops/m)[1]?.split(/^## /m)[0] ?? "";
  for (const m of crops.matchAll(/^\| `([^`]+)` \| [^|]+\| [^\n]*\((\d+:\d+)\) \|$/gm)) {
    if (page) map.set(m[1], `${page[1].split(":").slice(0, 2).join(":")}:${m[2]}`);
  }
  return map;
}

function buildEntries(catalog) {
  const figma = figmaSources(catalog);
  const entries = new Map();
  const also = new Map();
  for (const { id, text } of surfaceSections(catalog)) {
    for (const { file, direct } of referencedFiles(text)) {
      if (!direct) {
        also.set(file, [...(also.get(file) ?? []), id]);
        continue;
      }
      const m = NAME.exec(file);
      if (!m) throw new Error(`catalog.md: bad screenshot name ${file}`);
      const entry = { surface: m[1], state: m[2], theme: m[3], file: `screenshots/${file}` };
      if (figma.has(file)) entry.figma = figma.get(file);
      entries.set(file, entry);
    }
  }
  for (const [file, surfaces] of also) {
    const entry = entries.get(file);
    if (entry) entry.also = surfaces.sort();
  }
  return [...entries.values()].sort((a, b) => a.file.localeCompare(b.file));
}

function checkFiles(entries) {
  const onDisk = readdirSync(join(refs, "screenshots")).filter((f) => !f.startsWith("."));
  const listed = new Set(entries.map((e) => e.file.replace("screenshots/", "")));
  const missing = onDisk.filter((f) => !listed.has(f));
  const ghosts = [...listed].filter((f) => !onDisk.includes(f));
  for (const f of missing) console.error(`not in catalog.md: screenshots/${f}`);
  for (const f of ghosts) console.error(`catalog.md names a missing file: screenshots/${f}`);
  return missing.length + ghosts.length === 0;
}

const catalog = readFileSync(join(refs, "catalog.md"), "utf8");
const entries = buildEntries(catalog);
if (!checkFiles(entries)) process.exit(1);
writeFileSync(join(refs, "manifest.json"), JSON.stringify(entries, null, 2) + "\n");
console.log(`manifest.json: ${entries.length} references`);
