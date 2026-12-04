#!/usr/bin/env node
// Turns icons/svg/*.svg into icons/icon-set.generated.json (Phase 2.2.7): one
// entry per name in icon-names.ts, each with its viewBox and the inner markup
// of both styles. Data, not code, so it isn't held to the file size limits;
// icons/icon-set.ts gives it a type. Colors are already currentColor.
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const iconsDir = join(root, "apps/desktop/src/shared/design-system/icons");
const { iconSources, iconStyles } = await import(join(iconsDir, "icon-names.ts"));

// ANCHOR: svg_to_entry
function parse(file) {
  const svg = readFileSync(join(iconsDir, "svg", file), "utf8");
  const viewBox = svg.match(/viewBox="([^"]+)"/)?.[1];
  const body = svg
    .replace(/^[\s\S]*?<svg[^>]*>/, "")
    .replace(/<\/svg>\s*$/, "")
    .replace(/<!--[\s\S]*?-->/g, "")
    .replace(/\s*\n\s*/g, "")
    .trim();
  if (!viewBox || !body) throw new Error(`${file}: no viewBox or no content`);
  if (/black|#000/i.test(body)) throw new Error(`${file}: a color is not currentColor`);
  return { viewBox, body };
}
// ANCHOR_END: svg_to_entry

const set = {};
for (const [name, source] of Object.entries(iconSources)) {
  const derived = "derived" in source;
  const files = iconStyles.map((style) => (derived ? `${name}.${style}.derived.svg` : `${source.set}.${style}.svg`));
  const [regular, duotone] = files.map(parse);
  // Each style has its own viewBox: in the Figma export the duotone cell sits
  // 48px right of the regular one.
  set[name] = {
    viewBox: { regular: regular.viewBox, duotone: duotone.viewBox },
    regular: regular.body,
    duotone: duotone.body,
    derived,
  };
}

writeFileSync(join(iconsDir, "icon-set.generated.json"), JSON.stringify(set, null, 2) + "\n");
console.log(`icon-set.generated.json: ${Object.keys(iconSources).length} icons`);
