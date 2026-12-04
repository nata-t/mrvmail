import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Separator } from "./separator";

describe("Separator", () => {
  it("is decorative by default, in the divider tone", () => {
    const { container } = render(<Separator />);
    const line = container.querySelector('[data-slot="separator"]');
    expect(line).toHaveAttribute("role", "none");
    expect(line).toHaveClass("bg-divider");
  });

  it("is announced when it separates content, in the border tone", () => {
    render(<Separator decorative={false} orientation="vertical" tone="border" />);
    const line = screen.getByRole("separator");
    expect(line).toHaveAttribute("aria-orientation", "vertical");
    expect(line).toHaveClass("bg-border-subtle");
  });
});
