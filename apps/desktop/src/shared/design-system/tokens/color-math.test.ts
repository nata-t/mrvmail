import { describe, expect, it } from "vitest";

import { composite, contrastLabel, contrastRatio, parseColor, toHex } from "./color-math";

describe("contrastRatio", () => {
  it("measures on the WCAG scale", () => {
    expect(contrastRatio("#000000", "#ffffff")).toBeCloseTo(21, 5);
    expect(contrastRatio("#777777", "#777777")).toBe(1);
  });
});

describe("parseColor", () => {
  it("reads the forms getComputedStyle returns", () => {
    expect(parseColor("rgb(35, 131, 226)")).toEqual({ r: 35, g: 131, b: 226, a: 1 });
    expect(parseColor("rgba(0, 0, 0, 0.55)")).toEqual({ r: 0, g: 0, b: 0, a: 0.55 });
    expect(parseColor("rgb(0 0 0 / 0.08)")).toEqual({ r: 0, g: 0, b: 0, a: 0.08 });
    expect(parseColor("color(srgb 0.137 0.514 0.886)")).toEqual({ r: 35, g: 131, b: 226, a: 1 });
    expect(parseColor("var(--x)")).toBeNull();
  });

  it("composites translucent colors over the surface", () => {
    const black8 = { r: 0, g: 0, b: 0, a: 0.08 };
    expect(toHex(composite(black8, { r: 255, g: 255, b: 255, a: 1 }))).toBe("#ebebeb");
  });
});

describe("contrastLabel", () => {
  it("measures a computed color against its surface", () => {
    expect(contrastLabel("rgb(0, 0, 0)", "rgb(255, 255, 255)")).toBe("21.0:1");
    expect(contrastLabel("rgba(0, 0, 0, 0)", "rgb(255, 255, 255)")).toBe("");
  });
});
