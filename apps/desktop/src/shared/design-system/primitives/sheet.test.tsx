import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Sheet, SheetContent, SheetDescription, SheetTitle } from "./sheet";

function pressEscape() {
  fireEvent.keyDown(document.activeElement ?? document.body, { key: "Escape" });
}

function renderSheet(side?: "left" | "right") {
  render(
    <Sheet defaultOpen>
      <SheetContent {...(side ? { side } : {})}>
        <SheetTitle>Contact</SheetTitle>
        <SheetDescription>Recent messages.</SheetDescription>
      </SheetContent>
    </Sheet>,
  );
  return screen.getByRole("dialog", { name: "Contact" });
}

describe("Sheet", () => {
  it("is the 356-wide side panel on the right by default", () => {
    const panel = renderSheet();
    expect(panel).toHaveAttribute("data-side", "right");
    expect(panel).toHaveClass("w-(--side-panel-width)", "border-l", "bg-surface-sunken");
  });

  it("mirrors its border on the left", () => {
    expect(renderSheet("left")).toHaveClass("border-r");
  });

  it("closes with Escape", async () => {
    renderSheet();
    pressEscape();
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    });
  });
});
