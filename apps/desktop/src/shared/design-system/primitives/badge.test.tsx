import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Badge } from "./badge";

describe("Badge", () => {
  it("is the neutral label pill by default", () => {
    render(<Badge>Receipts</Badge>);
    const badge = screen.getByText("Receipts");
    expect(badge).toHaveAttribute("data-variant", "neutral");
    expect(badge).toHaveClass("h-5", "rounded-xs", "bg-pill-neutral", "text-pill-neutral-text");
  });

  it("shows counts as plain muted text, or an accent bubble", () => {
    render(
      <>
        <Badge variant="count">99+</Badge>
        <Badge variant="accent">3</Badge>
      </>,
    );
    expect(screen.getByText("99+")).toHaveClass("text-text-muted", "tabular-nums");
    expect(screen.getByText("3")).toHaveClass("rounded-full", "bg-primary");
  });

  it("has a red pill for warnings", () => {
    render(<Badge variant="danger">Not encrypted</Badge>);
    expect(screen.getByText("Not encrypted")).toHaveClass("bg-tag-red", "text-tag-red-text");
  });

  it("renders its child with the badge look (asChild)", () => {
    render(
      <Badge asChild>
        <a href="#receipts">Receipts</a>
      </Badge>,
    );
    expect(screen.getByRole("link", { name: "Receipts" })).toHaveClass("bg-pill-neutral");
  });
});
