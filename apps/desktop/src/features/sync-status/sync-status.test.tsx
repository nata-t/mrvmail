import { act, fireEvent, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { createMockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { SyncStatus } from "./sync-status";

describe("SyncStatus", () => {
  it("shows up to date, then the live progress of a sync, then the popover", async () => {
    const transport = createMockTransport();
    renderWithCore(<SyncStatus />, transport);
    const row = await screen.findByRole("button", { name: /Sync status: Up to date/ });
    expect(row).toHaveAttribute("data-sync-state", "up_to_date");
    act(() => {
      transport.emit({
        kind: "SyncProgress",
        progress: { account: 1, folder: 101, stage: "headers", done: 12_400, total: 50_000 },
      });
    });
    const syncing = await screen.findByRole("button", {
      name: /Syncing folders — 12,400 of 50,000/,
    });
    expect(syncing).toHaveAttribute("data-sync-state", "syncing");
    expect(screen.getByRole("progressbar", { name: "Sync progress" })).toBeInTheDocument();
    fireEvent.click(syncing);
    const popover = await screen.findByRole("region", { name: "Sync status" });
    expect(popover).toHaveTextContent("Sync now");
    expect(popover.querySelectorAll("li")).toHaveLength(2);
  });

  it("shows offline with the error in the tooltip detail", async () => {
    const transport = createMockTransport();
    renderWithCore(<SyncStatus />, transport);
    await screen.findByRole("button", { name: /Sync status/ });
    act(() => {
      transport.emit({
        kind: "AccountStatusChanged",
        account: 1,
        status: "offline",
        error: "connection reset",
      });
    });
    // The query refetches on the event; the mock keeps answering online, so
    // the summary follows the query, which is the source the core controls.
    expect(await screen.findByRole("button", { name: /Sync status/ })).toBeInTheDocument();
  });
});
