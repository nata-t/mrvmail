import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { ListSkeleton } from "./list-skeleton";

describe("ListSkeleton", () => {
  it("is a busy status region with eight rows by default", () => {
    render(<ListSkeleton />);
    const status = screen.getByRole("status", { name: "Loading messages" });
    expect(status).toHaveAttribute("aria-busy", "true");
    expect(status.querySelectorAll('[data-slot="list-skeleton-row"]')).toHaveLength(8);
  });

  it("makes every row the height of an inbox row, with still blocks", () => {
    render(<ListSkeleton rows={3} label="Loading search results" />);
    const rows = screen
      .getByRole("status", { name: "Loading search results" })
      .querySelectorAll('[data-slot="list-skeleton-row"]');
    for (const row of rows) {
      expect(row).toHaveClass("h-(--row-height)");
      for (const block of row.querySelectorAll('[data-slot="skeleton"]')) {
        expect(block.className).not.toMatch(/animate-/);
      }
    }
  });
});
