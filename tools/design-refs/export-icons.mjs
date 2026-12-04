#!/usr/bin/env node
// Writes the app's icon SVGs (Phase 2.2.7) into
// apps/desktop/src/shared/design-system/icons/svg/:
//   <set-name>.<style>.svg            cut from the Notion Icons export
//   <name>.<style>.derived.svg        built by icon-recipes.mjs
// The list of icons is iconSources in icons/icon-names.ts.
import { mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { iconSvg, loadSection, styleGroup } from "./icon-cells.mjs";
import { recipes } from "./icon-recipes.mjs";
import { bbox, paths, subpaths } from "./svg-path.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const iconsDir = join(root, "apps/desktop/src/shared/design-system/icons");
const outDir = join(iconsDir, "svg");
const { iconSources, iconStyles } = await import(join(iconsDir, "icon-names.ts"));
const section = loadSection(join(root, "design/references"));

// ANCHOR: derive_part
// One recipe part as SVG markup in 24×24 cell space.
function partMarkup(part, style) {
  const faint = style === "duotone" && part.alpha ? ' opacity="0.3"' : "";
  const width = part.scale && part.scale !== 1 ? ` stroke-width="${(1 / part.scale).toFixed(3)}"` : "";
  const fill = part.fill && style === "duotone" ? ' fill="currentColor" fill-opacity="0.3"' : "";
  const look = `stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"${width}${faint}${fill}`;
  if (part.draw) return `<path d="${part.draw}" ${look}/>`;
  const icon = section.meta.icons.find((i) => i.name === part.icon);
  if (!icon) throw new Error(`recipe uses unknown icon ${part.icon}`);
  const markup = styleGroup(section.svg, part.icon, "regular") ?? "";
  const ox = section.meta.export.margin + icon.x + 12;
  const oy = section.meta.export.margin + icon.y + 12;
  const parts = paths(markup).flatMap((p) => subpaths(p.d));
  // Boxes relative to the icon's own 24×24 cell, which is what recipes test.
  const boxes = parts.map(bbox).map((b) => ({ ...b, x0: b.x0 - ox, y0: b.y0 - oy, x1: b.x1 - ox, y1: b.y1 - oy }));
  const chosen = parts.filter((_, i) => part.pick(boxes[i], boxes));
  if (chosen.length === 0) throw new Error(`recipe picked nothing from ${part.icon}`);
  return `<path d="${chosen.join(" ")}" transform="${part.at} translate(${-ox} ${-oy})" ${look}/>`;
}
// ANCHOR_END: derive_part

function derivedSvg(name, style) {
  const body = recipes[name].map((part) => partMarkup(part, style)).join("\n");
  const note = `<!-- derived: ${iconSources[name].from}; see tools/design-refs/icon-recipes.mjs -->`;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none">\n${note}\n${body}\n</svg>\n`;
}

mkdirSync(outDir, { recursive: true });
for (const file of readdirSync(outDir)) if (file.endsWith(".svg")) rmSync(join(outDir, file));
let count = 0;
for (const [name, source] of Object.entries(iconSources)) {
  for (const style of iconStyles) {
    const derived = "derived" in source;
    if (derived && !recipes[name]) throw new Error(`no recipe for derived icon ${name}`);
    const svg = derived ? derivedSvg(name, style) : iconSvg(section, source.set, style);
    if (!svg) throw new Error(`${source.set} is not in the Notion Icons export`);
    const file = derived ? `${name}.${style}.derived.svg` : `${source.set}.${style}.svg`;
    writeFileSync(join(outDir, file), svg);
    count++;
  }
}
console.log(`icons/svg: ${count} files`);
