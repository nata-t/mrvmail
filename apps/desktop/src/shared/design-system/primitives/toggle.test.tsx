import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Toggle } from "./toggle";

describe("Toggle", () => {
  it("presses and unpresses, with the selected fill when on", () => {
    render(<Toggle aria-label="Bold">B</Toggle>);
    const toggle = screen.getByRole("button", { name: "Bold" });
    expect(toggle).toHaveAttribute("aria-pressed", "false");
    fireEvent.click(toggle);
    expect(toggle).toHaveAttribute("aria-pressed", "true");
    expect(toggle).toHaveClass("data-[state=on]:bg-surface-selected-nav");
  });

  it("is focusable with a visible ring", () => {
    render(<Toggle aria-label="Bold">B</Toggle>);
    const toggle = screen.getByRole("button", { name: "Bold" });
    toggle.focus();
    expect(toggle).toHaveFocus();
    expect(toggle).toHaveClass("focus-visible:ring-2", "focus-visible:ring-focus-ring");
  });
});
