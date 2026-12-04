// Cuts single icons out of the Notion Icons section export (Phase 2.2.7).
// The export keeps Figma's layer ids, so each icon is the
// <g id="Notion Icons / NAME"> group, and inside it one group per style.
// The cell origin comes from figma-export/notion-icons.json.
import { readFileSync } from "node:fs";
import { join } from "node:path";

// ANCHOR: cut_icon
export function loadSection(refs) {
  const meta = JSON.parse(readFileSync(join(refs, "figma-export/notion-icons.json"), "utf8"));
  const svg = readFileSync(join(refs, "figma-export", meta.export.file), "utf8");
  return { meta, svg };
}

// Returns the inner markup of one style group, or null if the drawing is
// missing. `set` is the Figma group prefix ("Notion Icons", "Office Club", …).
export function styleGroup(svg, name, style, set = "Notion Icons") {
  const start = svg.indexOf(`<g id="${set} / ${name}">`);
  if (start < 0) return null;
  const from = svg.indexOf(`<g id="Style=${style}`, start);
  const open = svg.indexOf(">", from) + 1;
  let depth = 1;
  let at = open;
  while (depth > 0) {
    const next = svg.slice(at).search(/<g[\s>]|<\/g>/);
    if (next < 0) throw new Error(`unclosed group for ${name} ${style}`);
    at += next;
    depth += svg.startsWith("</g>", at) ? -1 : 1;
    at = svg.indexOf(">", at) + 1;
  }
  return svg.slice(open, at - "</g>".length).trim();
}

// A standalone 24×24 SVG for one icon: same paths, viewBox on its cell, black
// replaced by currentColor so it follows the text color in both themes.
export function iconSvg({ meta, svg }, name, style) {
  const icon = meta.icons.find((i) => i.name === name);
  const body = icon && styleGroup(svg, name, style);
  if (!body) return null;
  const [dx, dy] = meta.export[`${style}_offset`];
  const x = meta.export.margin + icon.x + dx;
  const y = meta.export.margin + icon.y + dy;
  const colored = body.replaceAll('"black"', '"currentColor"').replace(/ id="[^"]*"/g, "");
  return `<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="${x} ${y} 24 24" fill="none">\n${colored}\n</svg>\n`;
}
// ANCHOR_END: cut_icon
