import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { OverlayEntry } from "./overlay-entry";

function pressEscape() {
  fireEvent.keyDown(document.activeElement ?? document.body, { key: "Escape" });
}

describe("OverlayEntry", () => {
  it("opens a dialog and closes it with Escape", async () => {
    render(<OverlayEntry />);
    fireEvent.click(screen.getByRole("button", { name: "Open dialog" }));
    const dialog = screen.getByRole("dialog", { name: "Rename folder" });
    expect(dialog).toHaveAttribute("data-slot", "dialog-content");
    pressEscape();
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    });
  });

  it("closes a side panel with its icon button", async () => {
    render(<OverlayEntry />);
    fireEvent.click(screen.getByRole("button", { name: "Open side panel" }));
    expect(screen.getByRole("dialog", { name: "Contact" })).toHaveAttribute("data-side", "right");
    fireEvent.click(screen.getByRole("button", { name: "Close" }));
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    });
  });

  it("gives an alert dialog the alertdialog role and a danger action", async () => {
    render(<OverlayEntry />);
    fireEvent.click(screen.getByRole("button", { name: "Open alert" }));
    expect(screen.getByRole("alertdialog", { name: "Empty the trash?" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Empty trash" })).toHaveAttribute(
      "data-variant",
      "danger",
    );
    pressEscape();
    await waitFor(() => {
      expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    });
  });

  it("shows a tooltip with its shortcut hint on focus", async () => {
    render(<OverlayEntry />);
    fireEvent.focus(screen.getByRole("button", { name: "Archive" }));
    const tooltip = await screen.findByRole("tooltip");
    expect(tooltip).toHaveTextContent("Archive");
    const hint = document.querySelector('[data-slot="tooltip-shortcut"]');
    expect(hint).toHaveTextContent("E");
  });

  it("opens a popover from its trigger", () => {
    render(<OverlayEntry />);
    fireEvent.click(screen.getByRole("button", { name: "Open popover" }));
    expect(screen.getByRole("dialog")).toHaveTextContent("Snooze until tomorrow morning.");
  });
});
