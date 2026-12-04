import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { CountBadge } from "./count-badge";
import { formatCount } from "./count-badge.logic";

describe("formatCount", () => {
  it("shows the number up to the cap, then the cap with a plus", () => {
    expect(formatCount(1)).toBe("1");
    expect(formatCount(99)).toBe("99");
    expect(formatCount(100)).toBe("99+");
    expect(formatCount(12, 9)).toBe("9+");
  });

  it("shows nothing for zero, negatives and non-numbers", () => {
    expect(formatCount(0)).toBe("");
    expect(formatCount(-3)).toBe("");
    expect(formatCount(Number.NaN)).toBe("");
  });
});

describe("CountBadge", () => {
  it("is the sidebar's muted number, read with its noun", () => {
    render(<CountBadge count={1200} noun="unread" />);
    const badge = screen.getByLabelText("99+ unread");
    expect(badge).toHaveTextContent("99+");
    expect(badge).toHaveClass("text-sm", "text-text-muted", "tabular-nums");
  });

  it("fills a bubble in the accent tone", () => {
    render(<CountBadge count={3} noun="drafts" tone="accent" />);
    expect(screen.getByLabelText("3 drafts")).toHaveClass("rounded-full", "bg-primary");
  });

  it("renders nothing for zero", () => {
    const { container } = render(<CountBadge count={0} noun="unread" />);
    expect(container).toBeEmptyDOMElement();
  });
});
