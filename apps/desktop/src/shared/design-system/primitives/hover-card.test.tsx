import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { HoverCard, HoverCardContent, HoverCardTrigger } from "./hover-card";

describe("HoverCard", () => {
  it("shows the floating panel and closes with Escape", async () => {
    render(
      <HoverCard defaultOpen>
        <HoverCardTrigger href="#ada">Ada Park</HoverCardTrigger>
        <HoverCardContent>ada@example.com</HoverCardContent>
      </HoverCard>,
    );
    const card = screen.getByText("ada@example.com");
    expect(card).toHaveAttribute("data-slot", "hover-card-content");
    expect(card).toHaveClass("bg-popover", "shadow-popover");
    fireEvent.keyDown(document.body, { key: "Escape" });
    await waitFor(() => {
      expect(screen.queryByText("ada@example.com")).not.toBeInTheDocument();
    });
  });
});
