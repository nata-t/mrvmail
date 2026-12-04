import { render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { PrimitivesSection } from "./primitives-section";

describe("PrimitivesSection", () => {
  it("shows every button variant, and the reference look-alikes", () => {
    render(<PrimitivesSection />);
    const entry = screen.getByRole("region", { name: "Button" });
    for (const variant of ["primary", "secondary", "ghost", "subtle", "danger", "link"]) {
      expect(within(entry).getByRole("button", { name: `${variant} icon` })).toBeInTheDocument();
    }
    expect(within(entry).getByRole("button", { name: "Auto label" })).toHaveAttribute(
      "data-variant",
      "secondary",
    );
  });

  it("forces hover and focus on through preview-only classes", () => {
    render(<PrimitivesSection />);
    expect(screen.getAllByRole("button", { name: "hover" })[0]).toHaveClass("force-hover");
    expect(screen.getAllByRole("button", { name: "focus" })[0]).toHaveClass("force-focus");
    expect(screen.getAllByRole("button", { name: "disabled" })[0]).toBeDisabled();
  });

  it("shows toggles and a single-choice group", () => {
    render(<PrimitivesSection />);
    const group = screen.getByRole("radiogroup", { name: "Reading pane" });
    expect(within(group).getByRole("radio", { name: "Split" })).toBeChecked();
  });
});
