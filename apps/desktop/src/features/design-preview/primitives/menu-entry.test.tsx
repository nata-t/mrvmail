import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { MenuEntry } from "./menu-entry";

function openDropdown() {
  const trigger = screen.getByRole("button", { name: "Open menu" });
  fireEvent.keyDown(trigger, { key: "Enter" });
  return screen.getByRole("menu");
}

describe("MenuEntry", () => {
  it("opens a dropdown with group labels, shortcuts and separators", () => {
    render(<MenuEntry />);
    const menu = openDropdown();
    const reply = within(menu).getByRole("menuitem", { name: /Reply/ });
    expect(within(reply).getByText("R")).toHaveAttribute("data-slot", "dropdown-menu-shortcut");
    expect(within(menu).getByText("Message")).toHaveAttribute("data-slot", "dropdown-menu-label");
    expect(within(menu).getAllByRole("separator")).toHaveLength(2);
    expect(within(menu).getByRole("menuitem", { name: /Delete/ })).toHaveAttribute(
      "data-variant",
      "danger",
    );
  });

  it("toggles a checkbox item", () => {
    render(<MenuEntry />);
    const item = within(openDropdown()).getByRole("menuitemcheckbox", { name: "Show snippets" });
    expect(item).toHaveAttribute("aria-checked", "true");
    fireEvent.click(item);
    expect(
      within(openDropdown()).getByRole("menuitemcheckbox", { name: "Show snippets" }),
    ).toHaveAttribute("aria-checked", "false");
  });

  it("opens a context menu on right-click", () => {
    render(<MenuEntry />);
    fireEvent.contextMenu(screen.getByText("Right-click here"));
    const menu = screen.getByRole("menu");
    expect(within(menu).getByRole("menuitem", { name: /Mark as unread/ })).toBeInTheDocument();
  });

  it("opens the palette, filters commands and closes with Escape", async () => {
    render(<MenuEntry />);
    fireEvent.click(screen.getByRole("button", { name: "Open command palette" }));
    const palette = screen.getByRole("dialog", { name: "Command palette" });
    expect(within(palette).getByText("Go to")).toBeInTheDocument();
    fireEvent.change(within(palette).getByRole("combobox"), { target: { value: "sent" } });
    await waitFor(() => {
      expect(within(palette).getAllByRole("option")).toHaveLength(1);
    });
    expect(within(palette).getByRole("option", { name: /Go to Sent/ })).toBeInTheDocument();
    fireEvent.keyDown(document.activeElement ?? document.body, { key: "Escape" });
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    });
  });
});
