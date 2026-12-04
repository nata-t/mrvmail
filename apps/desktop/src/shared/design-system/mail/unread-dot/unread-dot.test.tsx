import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { UnreadDot } from "./unread-dot";
import { UnreadDotPreview } from "./unread-dot.preview";

describe("UnreadDot", () => {
  it("is a 6px accent dot announced as unread", () => {
    render(<UnreadDot unread />);
    const dot = screen.getByRole("img", { name: "Unread" });
    expect(dot.firstElementChild).toHaveClass("size-1.5", "rounded-full", "bg-unread");
  });

  it("keeps an empty, hidden slot when read, so rows line up", () => {
    const { container } = render(<UnreadDot unread={false} />);
    const slot = container.querySelector('[data-slot="unread-dot"]');
    expect(slot).toHaveAttribute("aria-hidden", "true");
    expect(slot).toHaveClass("size-4");
    expect(slot?.firstElementChild).toHaveClass("bg-transparent");
  });

  it("toggles the read state as a labelled, focusable button", () => {
    const onToggle = vi.fn();
    render(<UnreadDot unread onToggle={onToggle} />);
    const button = screen.getByRole("button", { name: "Mark as read" });
    expect(button).toHaveClass("focus-visible:ring-focus-ring");
    button.focus();
    expect(button).toHaveFocus();
    fireEvent.click(button);
    expect(onToggle).toHaveBeenCalledOnce();
  });

  it("previews both states in both themes, and the toggle works", () => {
    render(<UnreadDotPreview />);
    fireEvent.click(screen.getAllByRole("button", { name: "Mark as read" })[0] as HTMLElement);
    expect(screen.getAllByRole("button", { name: "Mark as unread" })).toHaveLength(1);
  });
});
