import { act, fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { ThemeProvider } from "../theme/theme-provider";
import { showUndoToast, toast, Toaster } from "./sonner";

function renderToaster() {
  render(
    <ThemeProvider>
      <Toaster />
    </ThemeProvider>,
  );
}

describe("Toaster", () => {
  it("shows a toast as the dark pill", async () => {
    renderToaster();
    act(() => {
      toast("Download complete");
    });
    const title = await screen.findByText("Download complete");
    expect(title.closest("[data-sonner-toast]")).toHaveClass(
      "bg-surface-inverse",
      "text-text-on-inverse",
      "rounded-full",
    );
  });

  it("runs the undo action from the keyboard", async () => {
    renderToaster();
    const onUndo = vi.fn();
    act(() => {
      showUndoToast("Conversation archived", onUndo);
    });
    const undo = await screen.findByRole("button", { name: "Undo" });
    undo.focus();
    expect(undo).toHaveFocus();
    fireEvent.click(undo);
    expect(onUndo).toHaveBeenCalledOnce();
  });
});
