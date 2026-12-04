import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Textarea } from "./textarea";

describe("Textarea", () => {
  it("shares the input look and focus ring", () => {
    render(<Textarea aria-label="Comment" />);
    const area = screen.getByRole("textbox", { name: "Comment" });
    expect(area).toHaveClass("rounded-sm", "focus-visible:ring-focus-ring");
    area.focus();
    expect(area).toHaveFocus();
  });
});
