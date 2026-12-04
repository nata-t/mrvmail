import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Button } from "../../primitives/button";
import { EmptyState } from "./empty-state";
import { EmptyStatePreview } from "./empty-state.preview";

const drawingIn = (block: Element | null) => block?.querySelector("[data-illustration]");

describe("EmptyState", () => {
  it("shows the inbox-zero drawing by default, with the title and body", () => {
    render(<EmptyState title="You're all caught up" body="New mail will show up here." />);
    const block = screen.getByText("You're all caught up").closest('[data-slot="empty-state"]');
    expect(drawingIn(block)).toHaveAttribute("data-illustration", "inbox-zero");
    expect(screen.getByText("New mail will show up here.")).toHaveClass("text-text-muted");
  });

  it("uses the moment's drawing, small when inline, and an action", () => {
    render(
      <EmptyState
        moment="no-search-results"
        size="inline"
        title="No messages match"
        action={<Button>Search all mail</Button>}
      />,
    );
    const block = screen.getByText("No messages match").closest('[data-slot="empty-state"]');
    const drawing = drawingIn(block);
    expect(drawing).toHaveAttribute("data-illustration", "no-search-results");
    expect(drawing?.getAttribute("style")).toContain("var(--illustration-sm)");
    expect(screen.getByRole("button", { name: "Search all mail" })).toBeInTheDocument();
  });

  it("takes a replacement drawing but is never blank", () => {
    render(<EmptyState title="Custom" illustration={<span data-testid="own-drawing" />} />);
    expect(screen.getByTestId("own-drawing")).toBeInTheDocument();
  });

  it("previews both sizes in both themes", () => {
    render(<EmptyStatePreview />);
    expect(screen.getAllByText("You're all caught up")).toHaveLength(2);
  });
});
