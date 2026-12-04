import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { ThemeProvider, Toaster } from "@/shared/design-system";

import { FeedbackEntry } from "./feedback-entry";

function renderEntry() {
  return render(
    <ThemeProvider>
      <FeedbackEntry />
      <Toaster />
    </ThemeProvider>,
  );
}

describe("FeedbackEntry", () => {
  it("shows a toast as the dark pill", async () => {
    renderEntry();
    fireEvent.click(screen.getByRole("button", { name: "Show toast" }));
    const title = await screen.findByText("Download complete");
    expect(title.closest("[data-sonner-toast]")).toHaveClass("bg-surface-inverse", "rounded-full");
  });

  it("runs the undo action of an undo toast", async () => {
    renderEntry();
    fireEvent.click(screen.getByRole("button", { name: "Show undo toast" }));
    await screen.findByText("Conversation archived");
    act(() => {
      fireEvent.click(screen.getByRole("button", { name: "Undo" }));
    });
    expect(await screen.findByText("Moved back to Inbox")).toBeInTheDocument();
  });

  it("shows alerts with a role, and colors the danger one", () => {
    renderEntry();
    expect(screen.getAllByRole("alert")).toHaveLength(2);
    const [notice, failure] = screen.getAllByRole("alert") as [HTMLElement, HTMLElement];
    expect(within(notice).getByRole("button", { name: "Dismiss" })).toBeInTheDocument();
    expect(failure).toHaveClass("[&>svg]:text-danger");
  });

  it("shows badges, a progress bar and still skeletons", () => {
    renderEntry();
    expect(screen.getByText("Receipts")).toHaveAttribute("data-variant", "neutral");
    expect(screen.getByRole("progressbar", { name: "Syncing" })).toHaveAttribute(
      "aria-valuenow",
      "40",
    );
    for (const block of document.querySelectorAll('[data-slot="skeleton"]')) {
      expect(block.className).not.toMatch(/animate-/);
    }
  });
});
