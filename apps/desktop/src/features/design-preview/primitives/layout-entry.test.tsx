import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { LayoutEntry } from "./layout-entry";

describe("LayoutEntry", () => {
  it("switches tabs and marks the active one", () => {
    render(<LayoutEntry />);
    const accounts = screen.getByRole("tab", { name: "Accounts" });
    expect(screen.getByRole("tab", { name: "General" })).toHaveAttribute("data-state", "active");
    fireEvent.mouseDown(accounts);
    expect(accounts).toHaveAttribute("data-state", "active");
    expect(screen.getByRole("tabpanel")).toHaveTextContent("Connected mail accounts.");
  });

  it("splits the panes with a focusable separator", () => {
    render(<LayoutEntry />);
    const handle = document.querySelector('[data-slot="resizable-handle"]');
    expect(handle).toHaveAttribute("role", "separator");
    expect(handle).toHaveAttribute("tabindex", "0");
  });

  it("draws separators in their tone", () => {
    render(<LayoutEntry />);
    const lines = document.querySelectorAll('[data-slot="separator"]');
    expect([...lines].map((line) => line.getAttribute("data-tone"))).toEqual(["divider", "border"]);
    expect(lines[1]).toHaveClass("bg-border-subtle");
  });

  it("shows avatar initials as circles or squares", () => {
    render(<LayoutEntry />);
    const avatars = document.querySelectorAll('[data-slot="avatar"]');
    expect(avatars).toHaveLength(4);
    expect(avatars[0]).toHaveClass("rounded-full");
    expect(avatars[3]).toHaveClass("rounded-sm");
    expect(screen.getAllByText("AP")).toHaveLength(3);
  });

  it("scrolls the message list inside a scroll area", () => {
    render(<LayoutEntry />);
    expect(screen.getByText("Message 24").closest('[data-slot="scroll-area"]')).not.toBeNull();
  });
});
