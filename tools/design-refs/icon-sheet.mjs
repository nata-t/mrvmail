#!/usr/bin/env node
// Renders a contact sheet of icons, regular next to duotone (Phase 2.2.7), to
// compare exported and derived icons by eye.
//   node icon-sheet.mjs <out.png> <name|path.svg>…
// A name is cut from the Notion Icons export; a path ending in .svg is read
// as is (both styles are then looked up as <base>.regular.svg / .duotone.svg).
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";
import { iconSvg, loadSection } from "./icon-cells.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const STYLES = ["regular", "duotone"];
const TILE = 96;

function source(section, item, style) {
  if (!item.endsWith(".svg")) return iconSvg(section, item, style);
  const path = resolve(item.replace(/\.(regular|duotone)(\.derived)?\.svg$/, `.${style}$2.svg`));
  return existsSync(path) ? readFileSync(path, "utf8") : null;
}

async function tile(svg) {
  const black = Buffer.from(svg.replaceAll("currentColor", "#000"));
  return sharp(black, { density: 288 }).resize(TILE, TILE).flatten({ background: "#fff" }).png().toBuffer();
}

const [out, ...items] = process.argv.slice(2);
if (!out || items.length === 0) {
  console.error("usage: icon-sheet.mjs <out.png> <name|path.svg>…");
  process.exit(2);
}
const section = loadSection(join(root, "design/references"));
const tiles = [];
for (const [i, item] of items.entries()) {
  for (const [j, style] of STYLES.entries()) {
    const svg = source(section, item, style);
    if (!svg) {
      console.error(`missing: ${item} (${style})`);
      continue;
    }
    tiles.push({ input: await tile(svg), left: (i % 8) * 220 + j * 104, top: Math.floor(i / 8) * 110 + 4 });
  }
}
const height = Math.ceil(items.length / 8) * 110 + 8;
await sharp({ create: { width: 8 * 220, height, channels: 3, background: "#fff" } })
  .composite(tiles)
  .png()
  .toFile(out);
console.log(`${out}: ${tiles.length} tiles`);
