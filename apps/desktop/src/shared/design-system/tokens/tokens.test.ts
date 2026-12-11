/// <reference types="node" />

import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { describe, expect, it } from "vitest";

import {
  borderTokens,
  colorPrimitiveTokens,
  colorRoleTokens,
  componentTokens,
  effectRoleTokens,
  motionTokens,
  radiusTokens,
  spacingTokens,
  tokenGroups,
  typographyTokens,
  zIndexTokens,
} from "./tokens";

// Vitest stubs CSS imports (even "?raw"), so the files are read from disk.
// Plain paths: under jsdom the global URL is not the one node:fs accepts.
const here = dirname(fileURLToPath(import.meta.url));
const read = (name: string) => readFileSync(join(here, name), "utf8");
const primitivesCss = read("./primitives.css");
const lightCss = read("./semantic.light.css");
const darkCss = read("./semantic.dark.css");
const typographyCss = read("./typography.css");
const scaleCss = read("./scale.css");
const densityCss = read("./density.css");

// ANCHOR: parse_tokens
// Custom properties a CSS file defines ("--name: value;"), comments removed.
function definedTokens(css: string): Set<string> {
  const code = css.replace(/\/\*[\s\S]*?\*\//g, "");
  return new Set([...code.matchAll(/(--[a-z0-9_-]+)\s*:/g)].map((m) => m[1] ?? ""));
}

// Custom properties a CSS file reads through var(--name).
function referencedTokens(css: string): Set<string> {
  return new Set([...css.matchAll(/var\((--[a-z0-9_-]+)\)/g)].map((m) => m[1] ?? ""));
}
// ANCHOR_END: parse_tokens

const primitives = definedTokens(primitivesCss);
const light = definedTokens(lightCss);
const dark = definedTokens(darkCss);

// ANCHOR: color_token_tests
describe("color tokens", () => {
  it("defines every listed primitive, and lists every defined one", () => {
    expect([...primitives].sort()).toEqual([...colorPrimitiveTokens].sort());
  });

  it("defines every role token in both themes", () => {
    const roles = [...colorRoleTokens, ...effectRoleTokens].sort();
    expect([...light].sort()).toEqual(roles);
    expect([...dark].sort()).toEqual(roles);
  });

  it("builds role tokens only from defined primitives", () => {
    for (const css of [lightCss, darkCss]) {
      for (const name of referencedTokens(css)) {
        expect(primitives, `${name} is not a primitive`).toContain(name);
      }
    }
  });

  it("keeps raw color values out of the role files", () => {
    for (const css of [lightCss, darkCss]) {
      const code = css.replace(/\/\*[\s\S]*?\*\//g, "");
      expect(code).not.toMatch(/#[0-9a-f]{3,8}\b|rgba?\(|hsla?\(|oklch\(/i);
    }
  });
});
// ANCHOR_END: color_token_tests

describe("typography tokens", () => {
  it("defines every listed token, and lists every defined one", () => {
    expect([...definedTokens(typographyCss)].sort()).toEqual([...typographyTokens].sort());
  });

  it("points every font face at a bundled file", () => {
    const files = [...typographyCss.matchAll(/url\("\.\.\/fonts\/([^"]+)"\)/g)].map(
      (m) => m[1] ?? "",
    );
    expect(files).toHaveLength(8);
    for (const file of files) {
      expect(() => read(`../fonts/${file}`), file).not.toThrow();
    }
  });
});

describe("scale tokens", () => {
  const listed = [
    ...spacingTokens,
    ...radiusTokens,
    ...borderTokens,
    ...zIndexTokens,
    ...motionTokens,
    ...componentTokens,
  ];

  it("defines every listed token, and lists every defined one", () => {
    expect([...definedTokens(scaleCss)].sort()).toEqual([...listed].sort());
  });

  it("turns every duration off for reduced motion", () => {
    const reduced = scaleCss.split("prefers-reduced-motion: reduce")[1] ?? "";
    for (const name of motionTokens.filter((t) => t.startsWith("--duration"))) {
      expect(reduced).toMatch(new RegExp(`${name}:\\s*0ms`));
    }
  });
});

describe("density and font scale", () => {
  const block = (selector: string) => densityCss.split(selector)[1]?.split("}")[0] ?? "";

  it("changes row heights in every non-default density", () => {
    for (const density of ["compact", "relaxed"]) {
      expect(block(`[data-density="${density}"]`)).toMatch(/--row-height:/);
      expect(block(`[data-density="${density}"]`)).toMatch(/--sidebar-row-height:/);
    }
  });

  it("only overrides tokens that scale.css defines", () => {
    const scale = definedTokens(scaleCss);
    const densityOnly = densityCss.split("Font scale")[0] ?? "";
    for (const name of definedTokens(densityOnly)) {
      expect(scale, name).toContain(name);
    }
  });

  it("scales every text size by --font-scale", () => {
    for (const size of ["xs", "sm", "base", "lg", "xl", "2xl"]) {
      expect(typographyCss).toMatch(
        new RegExp(`--text-${size}:\\s*calc\\(\\s*\\d+px \\* var\\(--font-scale\\)\\s*\\)`),
      );
    }
    for (const step of ["sm", "lg", "xl"]) {
      expect(block(`[data-font-scale="${step}"]`)).toMatch(/--font-scale:/);
    }
  });
});

describe("every token file", () => {
  const cssFiles = readdirSync(here).filter((f) => f.endsWith(".css"));
  // tailwind-theme.css defines Tailwind theme keys, not tokens (tested below).
  const tokenFiles = cssFiles.filter((f) => f !== "tailwind-theme.css");
  const listed = new Set<string>(Object.values(tokenGroups).flat());

  it("lists every token any token file defines", () => {
    for (const file of tokenFiles) {
      for (const name of definedTokens(read(`./${file}`))) {
        expect(listed, `${name} in ${file}`).toContain(name);
      }
    }
  });

  it("is imported by theme.css", () => {
    const theme = read("../theme.css");
    for (const file of cssFiles) {
      expect(theme, file).toContain(`@import "./tokens/${file}";`);
    }
  });
});

describe("shadcn bridge", () => {
  const bridge = read("./shadcn-bridge.css");

  it("builds shadcn's variables only from our role and scale tokens", () => {
    const ours = new Set<string>([...colorRoleTokens, ...radiusTokens]);
    for (const name of referencedTokens(bridge)) {
      expect(ours, name).toContain(name);
    }
  });

  it("makes the primary button our accent", () => {
    expect(bridge).toMatch(/--primary:\s*var\(--accent\);/);
    expect(bridge).toMatch(/--primary-foreground:\s*var\(--accent-text\);/);
  });

  it("recomputes in nested theme containers", () => {
    expect(bridge).toMatch(/:root,\s*\[data-theme\]\s*\{/);
  });
});

describe("tailwind theme", () => {
  const theme = read("./tailwind-theme.css");

  it("removes Tailwind's default palette and scales", () => {
    for (const ns of ["color", "radius", "shadow", "text", "font-weight", "tracking", "font"]) {
      expect(theme, ns).toContain(`--${ns}-*: initial;`);
    }
  });

  it("exposes every color role as a utility color, except the clashing accent", () => {
    for (const role of colorRoleTokens.filter((t) => t !== "--accent")) {
      expect(theme, role).toContain(`--color-${role.slice(2)}: var(${role});`);
    }
    expect(theme).toContain("--color-accent: var(--surface-hover);");
  });

  it("points every spacing step at its density-aware token", () => {
    for (const step of spacingTokens) {
      expect(theme, step).toContain(`--spacing-${step.slice("--space-".length)}: var(${step});`);
    }
  });
});
