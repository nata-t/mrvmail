import { act, fireEvent, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { renderWithCore } from "@/test/render-with-core";

import { MessageList } from "../message-list";
import { defaultViewOptions } from "../message-list.queries";
import { createPerfTransport, perfMessage, PERF_ROWS } from "./perf-transport";

/** jsdom reads no CSS, so rows are the hook's fallback height. */
const ROW_HEIGHT = 40;

function renderBigList() {
  const transport = createPerfTransport();
  const windows = vi.spyOn(transport, "viewWindow");
  renderWithCore(
    <MessageList
      spec={{ kind: "Folder", value: 1 }}
      options={defaultViewOptions}
      selectedId={null}
      onSelect={() => undefined}
    />,
    transport,
  );
  return { windows };
}

function scrollTo(row: number) {
  const list = screen.getByRole("listbox", { name: "Messages" });
  act(() => {
    list.scrollTop = row * ROW_HEIGHT;
    fireEvent.scroll(list);
  });
}

describe("the virtual message list", () => {
  it("keeps only the rows near the viewport in the DOM", async () => {
    renderBigList();
    await screen.findByText(perfMessage(0).subject ?? "");
    expect(screen.getAllByRole("option").length).toBeLessThan(60);
    expect(PERF_ROWS).toBe(200_000);
  });

  // ANCHOR: scroll_to_50000
  it("scrolls to row 50,000 and shows its subject once its page arrives", async () => {
    const { windows } = renderBigList();
    await screen.findByText(perfMessage(0).subject ?? "");
    scrollTo(50_000);
    expect(await screen.findByText(perfMessage(50_000).subject ?? "")).toBeInTheDocument();
    // Pages 500 and the buffer page 501, 100 rows each.
    expect(windows).toHaveBeenCalledWith(1, 50_000, 100);
    expect(windows).toHaveBeenCalledWith(1, 50_100, 100);
  });
  // ANCHOR_END: scroll_to_50000

  it("draws skeleton rows while a page is loading", async () => {
    const { windows } = renderBigList();
    await screen.findByText(perfMessage(0).subject ?? "");
    windows.mockImplementation(() => new Promise(() => undefined));
    scrollTo(120_000);
    const skeletons = document.querySelectorAll('[data-slot="list-skeleton-row"]');
    expect(skeletons.length).toBeGreaterThan(0);
  });
});
