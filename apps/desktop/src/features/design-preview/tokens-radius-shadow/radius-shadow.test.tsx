import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { effectRoleTokens, radiusTokens } from "@/shared/design-system";

import { RadiusShadowSection } from "./radius-shadow-section";

describe("RadiusShadowSection", () => {
  it("shows a box per radius, including the button radius", () => {
    render(<RadiusShadowSection />);
    const boxes = screen.getByRole("region", { name: "Radius" }).querySelectorAll("[data-token]");
    expect(boxes).toHaveLength(radiusTokens.length + 1);
  });

  it("shows every shadow on a card, in both themes", () => {
    render(<RadiusShadowSection />);
    const shadows = effectRoleTokens.filter((t) => t.startsWith("--shadow-"));
    for (const theme of ["light", "dark"]) {
      const cards = screen
        .getByRole("group", { name: `${theme} theme` })
        .querySelectorAll("[data-token]");
      expect(cards).toHaveLength(shadows.length);
      expect(cards[0]?.getAttribute("style")).toContain(`var(${shadows[0] ?? ""})`);
    }
  });
});
