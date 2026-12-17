// Dark theme only: emails written for a white page often set dark text
// (Outlook's navy, greys). Any text below 4.5:1 against what is behind it
// gets a lighter shade of its own hue; text on the email's own light boxes
// is left alone, since it reads there.
(() => {
  if (document.documentElement.dataset.theme !== "dark") return;
  const MIN = 4.5;
  const parse = (value) => {
    const m = /rgba?\(([^)]+)\)/.exec(value);
    if (!m) return null;
    const [r, g, b, a = 1] = m[1].split(/[\s,/]+/).filter(Boolean).map(Number);
    return { r, g, b, a };
  };
  const channel = (v) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  };
  const luminance = (c) => 0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b);
  const contrast = (a, b) => {
    const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
    return (hi + 0.05) / (lo + 0.05);
  };
  const toHsl = ({ r, g, b }) => {
    const [x, y, z] = [r / 255, g / 255, b / 255];
    const max = Math.max(x, y, z);
    const min = Math.min(x, y, z);
    const l = (max + min) / 2;
    if (max === min) return [0, 0, l];
    const d = max - min;
    const s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    const h = max === x ? (y - z) / d + (y < z ? 6 : 0) : max === y ? (z - x) / d + 2 : (x - y) / d + 4;
    return [h / 6, s, l];
  };
  const fromHsl = (h, s, l) => {
    const q = l < 0.5 ? l * (1 + s) : l + s - l * s;
    const p = 2 * l - q;
    const hue = (t0) => {
      const t = (t0 + 1) % 1;
      if (t < 1 / 6) return p + (q - p) * 6 * t;
      if (t < 1 / 2) return q;
      if (t < 2 / 3) return p + (q - p) * (2 / 3 - t) * 6;
      return p;
    };
    return { r: hue(h + 1 / 3) * 255, g: hue(h) * 255, b: hue(h - 1 / 3) * 255, a: 1 };
  };
  const behind = new Map();
  const background = (element) => {
    if (!element) return parse(getComputedStyle(document.body).backgroundColor);
    if (behind.has(element)) return behind.get(element);
    const own = parse(getComputedStyle(element).backgroundColor);
    const found = own && own.a > 0.5 ? own : background(element.parentElement);
    behind.set(element, found);
    return found;
  };
  const hasText = (element) =>
    [...element.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim() !== "");
  for (const element of document.body.querySelectorAll("*")) {
    if (!hasText(element)) continue;
    const text = parse(getComputedStyle(element).color);
    const back = background(element);
    if (!text || !back || luminance(back) > 0.4 || contrast(text, back) >= MIN) continue;
    const [h, s, l] = toHsl(text);
    let lightness = Math.max(l, 1 - l);
    let fixed = fromHsl(h, s, lightness);
    while (contrast(fixed, back) < MIN && lightness < 1) {
      lightness = Math.min(1, lightness + 0.05);
      fixed = fromHsl(h, s, lightness);
    }
    const rgb = [fixed.r, fixed.g, fixed.b].map(Math.round).join(", ");
    element.style.setProperty("color", `rgb(${rgb})`, "important");
  }
})();
