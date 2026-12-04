import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Checkbox } from "./checkbox";

describe("Checkbox", () => {
  it("toggles, like the Figma 18px box when checked", () => {
    render(<Checkbox aria-label="Select" />);
    const box = screen.getByRole("checkbox", { name: "Select" });
    expect(box).not.toBeChecked();
    fireEvent.click(box);
    expect(box).toBeChecked();
    expect(box).toHaveClass("data-[state=checked]:bg-check", "size-4.5");
  });

  it("shows the focus ring when focused from the keyboard", async () => {
    render(<Checkbox aria-label="Select" />);
    const box = screen.getByRole("checkbox", { name: "Select" });
    box.focus();
    await waitFor(() => {
      expect(box).toHaveFocus();
    });
    expect(box).toHaveClass("focus-visible:ring-2", "focus-visible:ring-focus-ring");
  });
});
