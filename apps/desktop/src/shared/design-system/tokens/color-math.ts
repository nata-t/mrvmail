// Color math for the design system: WCAG contrast (tag palette, label pills)
// and reading the colors getComputedStyle returns (Design Preview swatches).

export interface Rgba {
  r: number;
  g: number;
  b: number;
  a: number;
}

// ANCHOR: contrast
/** WCAG relative luminance of a #rrggbb color. */
export function luminance(hex: string): number {
  const channels = [1, 3, 5].map((i) => Number.parseInt(hex.slice(i, i + 2), 16) / 255);
  const [r = 0, g = 0, b = 0] = channels.map((c) =>
    c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4,
  );
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** The WCAG contrast ratio between two #rrggbb colors (1 to 21). */
export function contrastRatio(a: string, b: string): number {
  const [hi = 0, lo = 0] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}
// ANCHOR_END: contrast

const clamp = (value: number) => Math.round(Math.min(Math.max(value, 0), 255));

/** "color(srgb 0.1 0.2 0.3 / 0.5)", what color-mix() computes to. */
function parseSrgb(css: string): Rgba | null {
  const m = /^color\(srgb\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)(?:\s*\/\s*([\d.]+))?\)$/.exec(css);
  if (!m) return null;
  const [, r = "0", g = "0", b = "0", a = "1"] = m;
  return {
    r: clamp(Number(r) * 255),
    g: clamp(Number(g) * 255),
    b: clamp(Number(b) * 255),
    a: Number(a),
  };
}

/** "rgb(1, 2, 3)", "rgba(1, 2, 3, 0.5)" or "rgb(1 2 3 / 0.5)". */
function parseRgb(css: string): Rgba | null {
  const m = /^rgba?\(([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)(?:[,\s/]+([\d.]+))?\)$/.exec(css);
  if (!m) return null;
  const [, r = "0", g = "0", b = "0", a = "1"] = m;
  return { r: clamp(Number(r)), g: clamp(Number(g)), b: clamp(Number(b)), a: Number(a) };
}

/** Parses a computed color; null for anything else. */
export function parseColor(css: string): Rgba | null {
  return parseSrgb(css) ?? parseRgb(css);
}

/** Lays a translucent color over an opaque one, as the screen shows it. */
export function composite(top: Rgba, base: Rgba): Rgba {
  const mix = (t: number, b: number) => Math.round(t * top.a + b * (1 - top.a));
  return { r: mix(top.r, base.r), g: mix(top.g, base.g), b: mix(top.b, base.b), a: 1 };
}

export function toHex({ r, g, b }: Rgba): string {
  return `#${[r, g, b].map((v) => v.toString(16).padStart(2, "0")).join("")}`;
}

/** "4.6:1" for a computed color on a computed surface, or "" if unreadable. */
export function contrastLabel(color: string, surface: string): string {
  const top = parseColor(color);
  const base = parseColor(surface);
  if (!top || !base || top.a === 0) return "";
  return `${contrastRatio(toHex(composite(top, base)), toHex(base)).toFixed(1)}:1`;
}
