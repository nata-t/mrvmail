import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { spacingTokens } from "@/shared/design-system";

import { SpaceSection } from "./space-section";

describe("SpaceSection", () => {
  it("draws one bar per spacing token, as wide as the token", () => {
    render(<SpaceSection />);
    const bars = [...document.querySelectorAll("[data-token]")];
    expect(bars.map((bar) => bar.getAttribute("data-token"))).toEqual([...spacingTokens]);
    expect(bars[0]?.getAttribute("style")).toContain("var(--space-0_5)");
  });
});
