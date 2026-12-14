import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { IconButton } from "./icon-button";
import { IconButtonPreview } from "./icon-button.preview";

describe("IconButton", () => {
  it("is a 28px ghost button named by its label, with a 16px Notion icon", () => {
    render(<IconButton icon="archive" label="Archive" />);
    const button = screen.getByRole("button", { name: "Archive" });
    expect(button).toHaveAttribute("data-variant", "ghost");
    expect(button).toHaveClass("h-7", "w-7");
    const icon = button.querySelector("[data-icon=archive]");
    expect(icon?.getAttribute("style")).toContain("var(--icon-sm)");
  });

  it("shows its label and shortcut in a tooltip on keyboard focus", async () => {
    render(<IconButton icon="archive" label="Archive" shortcut="e" />);
    fireEvent.focus(screen.getByRole("button", { name: "Archive" }));
    const tooltip = await screen.findByRole("tooltip");
    expect(tooltip).toHaveTextContent("Archive");
    const hint = document.querySelector('[data-slot="tooltip-content"] [data-slot="kbd-hint"]');
    expect(hint).toHaveTextContent("E");
  });

  it("shows the key bound to its command, and announces it", async () => {
    render(<IconButton icon="side-peek" label="Hide reader" commandId="layout.toggleReader" />);
    const button = screen.getByRole("button", { name: "Hide reader" });
    expect(button).toHaveAttribute("aria-keyshortcuts", "F8");
    fireEvent.focus(button);
    await screen.findByRole("tooltip");
    const hint = document.querySelector('[data-slot="tooltip-content"] [data-slot="kbd-hint"]');
    expect(hint).toHaveTextContent("F8");
  });

  it("runs its action and shows a focus ring", () => {
    const onClick = vi.fn();
    render(<IconButton icon="trash" label="Delete" onClick={onClick} />);
    const button = screen.getByRole("button", { name: "Delete" });
    expect(button).toHaveClass("focus-visible:ring-focus-ring");
    fireEvent.click(button);
    expect(onClick).toHaveBeenCalledOnce();
  });

  it("announces a pressed toggle and fills it", () => {
    render(<IconButton icon="star" label="Unstar" pressed />);
    const button = screen.getByRole("button", { name: "Unstar" });
    expect(button).toHaveAttribute("aria-pressed", "true");
    expect(button).toHaveClass("aria-pressed:bg-surface-selected-nav");
  });

  it("is smaller in dense rows", () => {
    render(<IconButton icon="reply" label="Reply" size="xs" />);
    expect(screen.getByRole("button", { name: "Reply" })).toHaveClass("h-6", "w-6");
  });

  it("previews a toolbar whose star toggles, in both themes", () => {
    render(<IconButtonPreview />);
    expect(screen.getAllByRole("toolbar", { name: "Message actions" })).toHaveLength(2);
    fireEvent.click(screen.getAllByRole("button", { name: "Star" })[0] as HTMLElement);
    expect(screen.getByRole("button", { name: "Unstar" })).toHaveAttribute("aria-pressed", "true");
  });
});
