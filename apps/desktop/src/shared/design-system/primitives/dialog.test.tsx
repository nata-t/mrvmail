import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Dialog, DialogContent, DialogDescription, DialogTitle, DialogTrigger } from "./dialog";

function pressEscape() {
  fireEvent.keyDown(document.activeElement ?? document.body, { key: "Escape" });
}

function renderDialog() {
  render(
    <Dialog>
      <DialogTrigger>Open</DialogTrigger>
      <DialogContent>
        <DialogTitle>Rename folder</DialogTitle>
        <DialogDescription>The new name shows in the sidebar.</DialogDescription>
        <input aria-label="Name" />
      </DialogContent>
    </Dialog>,
  );
  fireEvent.click(screen.getByRole("button", { name: "Open" }));
  return screen.getByRole("dialog", { name: "Rename folder" });
}

describe("Dialog", () => {
  it("is a modal dialog on the raised panel, with focus inside", async () => {
    const dialog = renderDialog();
    expect(dialog).toHaveClass("bg-surface-raised", "rounded-lg", "shadow-dialog");
    await waitFor(() => {
      expect(dialog).toContainElement(document.activeElement as HTMLElement);
    });
  });

  it("closes with Escape and returns focus to the trigger", async () => {
    renderDialog();
    pressEscape();
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    });
    expect(screen.getByRole("button", { name: "Open" })).toHaveFocus();
  });

  it("closes with its Notion close icon button", async () => {
    renderDialog();
    const close = screen.getByRole("button", { name: "Close" });
    expect(close.querySelector("[data-icon=close]")).not.toBeNull();
    fireEvent.click(close);
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    });
  });
});
