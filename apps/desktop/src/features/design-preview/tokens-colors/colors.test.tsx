import { render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import {
  colorPrimitiveTokens,
  colorRoleTokens,
  effectRoleTokens,
  tagTokens,
} from "@/shared/design-system";

import { ColorsSection } from "./colors-section";

const illustrationColors = effectRoleTokens.filter((t) => t.startsWith("--illustration-"));

describe("ColorsSection", () => {
  it("shows every role and tag token in both themes, and the palette once", () => {
    render(<ColorsSection />);
    for (const theme of ["light", "dark"]) {
      const groups = screen.getAllByRole("group", { name: `${theme} theme` });
      expect(groups).toHaveLength(2);
      const [roles, tags] = groups as [HTMLElement, HTMLElement];
      expect(roles.querySelectorAll("[data-token]")).toHaveLength(
        colorRoleTokens.length + illustrationColors.length,
      );
      expect(tags.querySelectorAll("[data-token]")).toHaveLength(tagTokens.length);
    }
    const palette = screen.getByRole("region", { name: "Color palette" });
    expect(palette.querySelectorAll("[data-token]")).toHaveLength(colorPrimitiveTokens.length);
    expect(within(palette).getByText("--gray-925")).toBeInTheDocument();
  });
});
