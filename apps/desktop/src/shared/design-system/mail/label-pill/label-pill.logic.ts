// ANCHOR: readable_text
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

/**
 * Text for a label with a custom color, as Thunderbird decides it
 * (TagUtils.isColorContrastEnough): black when black reaches AAA (7:1) on
 * the fill, white otherwise.
 */
export function readableTextOn(fill: string): "#000000" | "#ffffff" {
  return contrastRatio(fill, "#000000") >= 7 ? "#000000" : "#ffffff";
}
// ANCHOR_END: readable_text

/** True for a #rrggbb color, the only custom form a label color takes. */
export function isHexColor(value: string): boolean {
  return /^#[0-9a-f]{6}$/i.test(value);
}
