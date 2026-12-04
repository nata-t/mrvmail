import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Icon } from "./icon";
import { iconSources, iconStyles, type IconName } from "./icon-names";
import { iconSet } from "./icon-set";

const names = Object.keys(iconSources) as IconName[];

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

  it("draws the requested style", () => {
    const { container } = render(<Icon name="inbox" style="duotone" />);
    const svg = container.querySelector("svg");
    expect(svg).toHaveAttribute("data-icon-style", "duotone");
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
});
