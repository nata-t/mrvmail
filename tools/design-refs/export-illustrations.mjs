#!/usr/bin/env node
// Writes the Club illustrations (Phase 2.2.7a) into
// apps/desktop/src/shared/design-system/illustrations/svg/<set>/<name>.<style>.svg,
// cut from the three section exports in design/references/figma-export/.
// Each drawing's background card (a #F5F5F4 rect) gives its viewBox and is
// dropped; the four colors become theme tokens, so drawings work in dark mode.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { styleGroup } from "./icon-cells.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const exportDir = join(root, "design/references/figma-export");
const outDir = join(root, "apps/desktop/src/shared/design-system/illustrations/svg");
const SETS = { "notion-club": "Notion Club", "office-club": "Office Club", "ecommerce-club": "Ecommerce Club" };

// ANCHOR: color_tokens
// Figma colors → CSS properties on the element (var() is reliable in a style
// attribute, not in presentation attributes).
const COLORS = {
  black: "var(--illustration-ink)",
  white: "var(--illustration-paper)",
  "#A0A0A0": "var(--illustration-tone)",
};

function tokenizeColors(tag) {
  const style = [];
  const rest = tag.replace(/ (fill|stroke)="(black|white|#A0A0A0)"/g, (_, prop, color) => {
    style.push(`${prop}:${COLORS[color]}`);
    return "";
  });
  if (style.length === 0) return rest;
  return rest.replace(/(\/?>)$/, ` style="${style.join(";")}"$1`);
}
// ANCHOR_END: color_tokens

// Keeps only ids something refers to (masks), prefixed so drawings shown on
// the same page can't pick up each other's masks.
function scopeIds(body, prefix) {
  const used = new Set([...body.matchAll(/url\(#([^)]+)\)/g)].map((m) => m[1]));
  return body
    .replace(/ id="([^"]*)"/g, (all, id) => (used.has(id) ? ` id="${prefix}-${id}"` : ""))
    .replace(/url\(#([^)]+)\)/g, (_, id) => `url(#${prefix}-${id})`);
}

function drawing(svg, set, name, style) {
  const group = styleGroup(svg, name, style, SETS[set]);
  if (!group) throw new Error(`${set}/${name} ${style}: not in the export`);
  const card = group.match(/<rect width="(\d+)" height="(\d+)" transform="translate\(([\d.]+) ([\d.]+)\) scale\(([\d.]+)\)" fill="#F5F5F4"\/>/);
  if (!card) throw new Error(`${set}/${name} ${style}: no background card`);
  const [, w, h, x, y, s] = card.map(Number);
  const viewBox = [x, y, w * s, h * s].map((n) => +n.toFixed(4)).join(" ");
  const body = scopeIds(group.replace(card[0], ""), `${set}-${name}-${style}`).replace(/<[a-z][^>]*>/g, tokenizeColors);
  if (/"(black|white|#A0A0A0)"/.test(body)) throw new Error(`${set}/${name}: a color was not tokenized`);
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${viewBox}" fill="none">\n${body.trim()}\n</svg>\n`;
}

const meta = JSON.parse(readFileSync(join(exportDir, "club-illustrations.json"), "utf8"));
rmSync(outDir, { recursive: true, force: true });
let count = 0;
for (const set of Object.keys(SETS)) {
  const svg = readFileSync(join(exportDir, `${set}-components.svg`), "utf8");
  mkdirSync(join(outDir, set), { recursive: true });
  for (const { name } of meta.sets[set].illustrations) {
    for (const style of ["regular", "duotone"]) {
      writeFileSync(join(outDir, set, `${name}.${style}.svg`), drawing(svg, set, name, style));
      count++;
    }
  }
}
console.log(`illustrations/svg: ${count} files`);
