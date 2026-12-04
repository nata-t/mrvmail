/// <reference types="node" />

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { describe, expect, it } from "vitest";

import { contrastRatio as contrast } from "../mail/label-pill/label-pill.logic";
import { tagHues, tagTokens } from "./tokens.tags";

const css = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "tags.css"), "utf8");

/** The "--name: #hex" pairs in one theme block of tags.css. */
function themeValues(theme: "light" | "dark"): Map<string, string> {
  const block = css.split(`[data-theme="${theme}"]`)[1]?.split("}")[0] ?? "";
  return new Map(
    [...block.matchAll(/(--tag-[a-z-]+):\s*(#[0-9a-f]{6})/g)].map((m) => [m[1] ?? "", m[2] ?? ""]),
  );
}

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
