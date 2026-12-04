/// <reference types="node" />

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { describe, expect, it } from "vitest";

import { tagHues, tagTokens } from "./tokens.tags";

const css = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "tags.css"), "utf8");

/** The "--name: #hex" pairs in one theme block of tags.css. */
function themeValues(theme: "light" | "dark"): Map<string, string> {
  const block = css.split(`[data-theme="${theme}"]`)[1]?.split("}")[0] ?? "";
  return new Map(
    [...block.matchAll(/(--tag-[a-z-]+):\s*(#[0-9a-f]{6})/g)].map((m) => [m[1] ?? "", m[2] ?? ""]),
  );
}

// ANCHOR: contrast
// WCAG relative luminance and contrast ratio, as Thunderbird's
// TagUtils.isColorContrastEnough uses through Color.isContrastRatioAcceptable.
function luminance(hex: string): number {
  const channels = [1, 3, 5].map((i) => Number.parseInt(hex.slice(i, i + 2), 16) / 255);
  const [r = 0, g = 0, b = 0] = channels.map((c) =>
    c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4,
  );
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return ((hi ?? 0) + 0.05) / ((lo ?? 0) + 0.05);
}
// ANCHOR_END: contrast

describe("tag palette", () => {
  it.each(["light", "dark"] as const)("defines every listed token in %s", (theme) => {
    expect([...themeValues(theme).keys()].sort()).toEqual([...tagTokens].sort());
  });

  it.each(["light", "dark"] as const)("keeps every hue readable in %s (AA, 4.5:1)", (theme) => {
    const values = themeValues(theme);
    for (const hue of tagHues) {
      const ratio = contrast(
        values.get(`--tag-${hue}`) ?? "",
        values.get(`--tag-${hue}-text`) ?? "",
      );
      expect(ratio, `${theme} ${hue}`).toBeGreaterThanOrEqual(4.5);
    }
  });
});
