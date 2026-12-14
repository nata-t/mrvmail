import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { createMockTransport, FolderFlag, type FolderNode } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { MessagePane } from "./message-pane";

const workInbox: FolderNode = {
  id: 105,
  account_id: 1,
  parent_id: 100,
  name: "Inbox",
  flags: FolderFlag.Inbox,
  total_count: 785,
  unread_count: 107,
  children: [],
};

const noSelection = { selectedId: null, onSelect: () => undefined };

async function firstRowText() {
  const list = await screen.findByRole("listbox", { name: "Messages" });
  return within(list).getAllByRole("option")[0]?.textContent ?? "";
}

describe("MessagePane", () => {
  it("heads the list with the folder's name and count", async () => {
    renderWithCore(<MessagePane folder={workInbox} {...noSelection} />);
    expect(screen.getByRole("heading", { name: "Inbox" })).toBeInTheDocument();
    expect(screen.getByText("785")).toBeInTheDocument();
    await screen.findByRole("listbox", { name: "Messages" });
  });

  it("reopens the view sorted by subject, changing the first row", async () => {
    const transport = createMockTransport();
    const open = vi.spyOn(transport, "openView");
    renderWithCore(<MessagePane folder={workInbox} {...noSelection} />, transport);
    const before = await firstRowText();

    fireEvent.keyDown(screen.getByRole("button", { name: "Sort and view" }), { key: "Enter" });
    fireEvent.click(await screen.findByRole("menuitemradio", { name: "Subject" }));

    await waitFor(() => {
      expect(open).toHaveBeenLastCalledWith(
        { kind: "Folder", value: 105 },
        { sort: "Subject", descending: false, grouping: "Unthreaded" },
      );
    });
    await waitFor(async () => {
      expect(await firstRowText()).not.toBe(before);
    });
  });

  it("switches to threads from the same menu", async () => {
    const transport = createMockTransport();
    const open = vi.spyOn(transport, "openView");
    renderWithCore(<MessagePane folder={workInbox} {...noSelection} />, transport);
    await screen.findByRole("listbox", { name: "Messages" });
    fireEvent.keyDown(screen.getByRole("button", { name: "Sort and view" }), { key: "Enter" });
    fireEvent.click(await screen.findByRole("menuitemradio", { name: "Threaded" }));
    await waitFor(() => {
      expect(open).toHaveBeenLastCalledWith(
        expect.anything(),
        expect.objectContaining({ grouping: "Threaded" }),
      );
    });
  });
});
