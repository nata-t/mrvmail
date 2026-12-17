// The frame's dark-theme contrast fix (crates/mrv-core/src/content/frame_dark_colors.js),
// run in jsdom: dark text on the dark page is lightened in its own hue; text
// already readable, or on the email's own light box, is left alone.
import { readFileSync } from "node:fs";
import path from "node:path";

import { beforeEach, describe, expect, it } from "vitest";

const SCRIPT = readFileSync(
  path.resolve(import.meta.dirname, "../../../../crates/mrv-core/src/content/frame_dark_colors.js"),
  "utf8",
);

function run(theme: string) {
  document.documentElement.dataset.theme = theme;
  // Runs the script's text, as the frame does; it is a crate asset, not a module.
  // eslint-disable-next-line @typescript-eslint/no-implied-eval, @typescript-eslint/no-unsafe-call
  new Function(SCRIPT)();
}

beforeEach(() => {
  document.body.style.backgroundColor = "rgb(25, 25, 25)";
  document.body.innerHTML = `
    <p id="navy" style="color: rgb(31, 78, 121)">Dear Mesay,</p>
    <p id="light" style="color: rgb(224, 224, 224)">Fine already</p>
    <div style="background-color: rgb(255, 255, 255)"><p id="boxed" style="color: rgb(34, 34, 34)">On white</p></div>`;
});

const color = (id: string) => document.getElementById(id)?.style.color ?? "";

describe("frame dark colors", () => {
  it("lightens dark text in its own hue, in the dark theme", () => {
    run("dark");
    const [r, g, b] = color("navy").match(/\d+/g)?.map(Number) ?? [];
    expect(b).toBeGreaterThan(r ?? 255); // still blue
    expect((r ?? 0) + (g ?? 0) + (b ?? 0)).toBeGreaterThan(400); // and light
    expect(color("light")).toBe("rgb(224, 224, 224)");
    expect(color("boxed")).toBe("rgb(34, 34, 34)");
  });

  it("does nothing in the light theme", () => {
    run("light");
    expect(color("navy")).toBe("rgb(31, 78, 121)");
  });
});
