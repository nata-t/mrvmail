import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Skeleton } from "./skeleton";

describe("Skeleton", () => {
  it("is a still block hidden from assistive technology", () => {
    const { container } = render(<Skeleton className="h-4 w-20" />);
    const block = container.querySelector('[data-slot="skeleton"]');
    expect(block).toHaveAttribute("aria-hidden", "true");
    expect(block).toHaveClass("bg-surface-hover", "rounded-sm");
    expect(block?.className).not.toMatch(/animate-/);
  });
});
