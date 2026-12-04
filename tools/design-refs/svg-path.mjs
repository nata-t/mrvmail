// Minimal SVG path helpers for the icon tools (Phase 2.2.7). Figma exports
// absolute commands only (M L H V C Q Z), so no relative-command handling.

// Splits a path's d attribute into subpaths, one per M command.
export function subpaths(d) {
  return d
    .split(/(?=M)/)
    .map((s) => s.trim())
    .filter(Boolean);
}

// Bounding box of the points in a subpath (control points included, which is
// close enough to pick parts apart).
export function bbox(d) {
  const xs = [];
  const ys = [];
  let cmd = "";
  let args = [];
  const flush = () => {
    if (cmd === "H") args.forEach((x) => xs.push(x));
    else if (cmd === "V") args.forEach((y) => ys.push(y));
    else for (let i = 0; i + 1 < args.length; i += 2) xs.push(args[i]), ys.push(args[i + 1]);
  };
  for (const token of d.match(/[MLHVCQZ]|-?\d*\.?\d+(?:e-?\d+)?/g) ?? []) {
    if (/[A-Z]/.test(token)) {
      flush();
      cmd = token;
      args = [];
    } else args.push(Number(token));
  }
  flush();
  const box = { x0: Math.min(...xs), y0: Math.min(...ys), x1: Math.max(...xs), y1: Math.max(...ys) };
  return { ...box, w: box.x1 - box.x0, h: box.y1 - box.y0, area: (box.x1 - box.x0) * (box.y1 - box.y0) };
}

// The d attribute and drawing attributes of every <path> in a group's markup.
export function paths(markup) {
  return [...markup.matchAll(/<path([^>]*)\/>/g)].map((m) => {
    const attrs = m[1] ?? "";
    const d = attrs.match(/ d="([^"]+)"/)?.[1] ?? "";
    const rest = attrs.replace(/ d="[^"]+"/, "").replace(/ id="[^"]*"/, "").trim();
    return { d, attrs: rest };
  });
}
