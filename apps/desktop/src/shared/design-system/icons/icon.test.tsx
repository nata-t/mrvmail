import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Icon } from "./icon";
import { iconSources, iconStyles, type IconName, type IconStyle } from "./icon-names";
import { iconSet } from "./icon-set";

const names = Object.keys(iconSources) as IconName[];

// True when the first point of the style's path lies inside its viewBox.
function startsInside(name: IconName, style: IconStyle): boolean {
  const [x = 0, y = 0, w = 0, h = 0] = iconSet[name].viewBox[style].split(" ").map(Number);
  const start = /M\s*(-?[\d.]+)[ ,](-?[\d.]+)/.exec(iconSet[name][style]);
  const [px, py] = [Number(start?.[1]), Number(start?.[2])];
  return px >= x && px <= x + w && py >= y && py <= y + h;
}

describe("Icon", () => {
  it("is decorative unless it has a label", () => {
    const { container } = render(<Icon name="inbox" />);
    expect(container.querySelector("svg")).toHaveAttribute("aria-hidden", "true");

    render(<Icon name="search" label="Search" />);
    expect(screen.getByRole("img", { name: "Search" })).toBeInTheDocument();
  });

  it("sizes itself from the --icon-* tokens", () => {
    const { container } = render(<Icon name="inbox" size="sm" />);
    expect(container.querySelector("svg")?.getAttribute("style")).toContain("var(--icon-sm)");
  });

  it("draws the requested style with that style's viewBox", () => {
    const { container } = render(<Icon name="inbox" style="duotone" />);
    const svg = container.querySelector("svg");
    expect(svg).toHaveAttribute("data-icon-style", "duotone");
    expect(svg).toHaveAttribute("viewBox", iconSet.inbox.viewBox.duotone);
    const paths = iconSet.inbox.duotone.match(/<path/g)?.length;
    expect(svg?.querySelectorAll("path")).toHaveLength(paths ?? -1);
  });
});

describe("icon set", () => {
  it("has both styles for every mapped name, colored with currentColor", () => {
    for (const name of names) {
      for (const style of iconStyles) {
        const markup = iconSet[name][style];
        expect(markup, `${name} ${style}`).toContain("currentColor");
        expect(markup, `${name} ${style}`).not.toMatch(/black|#000/i);
      }
    }
  });

  it("marks exactly the derived names as derived", () => {
    for (const name of names) {
      expect(iconSet[name].derived, name).toBe("derived" in iconSources[name]);
    }
  });

  // A style drawn outside its viewBox renders blank: in the Figma export the
  // duotone cell sits 48px right of the regular one. Derived icons place their
  // strokes with transforms inside a fixed 0 0 24 24 box, so only icons cut
  // from the sample are checked by coordinates.
  it("draws every sample icon's styles inside their own viewBox", () => {
    for (const name of names.filter((n) => !iconSet[n].derived)) {
      for (const style of iconStyles) {
        expect(startsInside(name, style), `${name} ${style}`).toBe(true);
      }
    }
  });
});
