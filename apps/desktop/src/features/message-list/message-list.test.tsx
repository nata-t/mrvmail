import { act, fireEvent, screen, waitFor } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";

import { createMockTransport, type ViewHandle } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { MessageList } from "./message-list";
import { defaultViewOptions } from "./message-list.queries";
import { FIRST_ROWS_MARK } from "./use-first-rows-mark";
import { PAGE_SIZE } from "./virtual/virtual-rows.logic";

const workInbox = { kind: "Folder", value: 105 } as const;
const noSelection = { selectedId: null, onSelect: () => undefined };
const outbox = { kind: "Folder", value: 205 } as const;

function spyOnViews() {
  const transport = createMockTransport();
  const opened: ViewHandle[] = [];
  const open = transport.openView.bind(transport);
  vi.spyOn(transport, "openView").mockImplementation(async (spec, options) => {
    const handle = await open(spec, options);
    opened.push(handle);
    return handle;
  });
  return {
    transport,
    opened,
    windows: vi.spyOn(transport, "viewWindow"),
    closed: vi.spyOn(transport, "closeView"),
  };
}

describe("MessageList", () => {
  it("shows the first page of the folder's messages", async () => {
    renderWithCore(<MessageList spec={workInbox} options={defaultViewOptions} {...noSelection} />);
    const list = await screen.findByRole("listbox", { name: "Messages" });
    const shown = list.querySelectorAll('[role="option"]').length;
    expect(shown).toBeGreaterThan(0);
    expect(shown).toBeLessThanOrEqual(2 * PAGE_SIZE);
  });

  it("refetches its rows when the core says its view changed", async () => {
    const { transport, opened, windows } = spyOnViews();
    renderWithCore(
      <MessageList spec={workInbox} options={defaultViewOptions} {...noSelection} />,
      transport,
    );
    await screen.findAllByRole("option");
    const fetched = windows.mock.calls.length;
    expect(fetched).toBeGreaterThan(0);

    transport.emit({ kind: "MessagesChanged", view_ids: [999] });
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(windows).toHaveBeenCalledTimes(fetched);
    transport.emit({ kind: "MessagesChanged", view_ids: [opened.at(-1) ?? -1] });
    await waitFor(() => {
      expect(windows.mock.calls.length).toBeGreaterThan(fetched);
    });
  });

  it("closes its view on unmount and reopens when the options change", async () => {
    const { transport, opened, closed } = spyOnViews();
    const view = renderWithCore(
      <MessageList spec={workInbox} options={defaultViewOptions} {...noSelection} />,
      transport,
    );
    await screen.findByRole("listbox");
    const first = opened.at(-1);

    view.rerender(
      <MessageList
        spec={workInbox}
        options={{ ...defaultViewOptions, sort: "Subject" }}
        {...noSelection}
      />,
    );
    await waitFor(() => {
      expect(closed).toHaveBeenCalledWith(first);
    });
    await waitFor(() => {
      expect(opened.at(-1)).not.toBe(first);
    });

    view.unmount();
    // A released view closes a tick later, in case the list remounts at once.
    await waitFor(() => {
      expect(closed).toHaveBeenLastCalledWith(opened.at(-1));
    });
  });

  it("says so when the folder is empty", async () => {
    renderWithCore(<MessageList spec={outbox} options={defaultViewOptions} {...noSelection} />);
    expect(await screen.findByText("Nothing here")).toBeInTheDocument();
  });

  it("says the server still holds messages when none are downloaded", async () => {
    renderWithCore(
      <MessageList spec={outbox} options={defaultViewOptions} remoteTotal={2} {...noSelection} />,
    );
    expect(
      await screen.findByText("Messages for this folder haven't been downloaded yet"),
    ).toBeInTheDocument();
    expect(screen.getByText(/The server holds 2 messages here/)).toBeInTheDocument();
  });

  it("keeps the selected message selected when the view refreshes", async () => {
    const { transport, opened } = spyOnViews();
    function Selecting() {
      const [selectedId, setSelectedId] = useState<number | null>(null);
      return (
        <MessageList
          spec={workInbox}
          options={defaultViewOptions}
          selectedId={selectedId}
          onSelect={(message) => {
            setSelectedId(message.id);
          }}
        />
      );
    }
    renderWithCore(<Selecting />, transport);
    const rows = await screen.findAllByRole("option");
    const third = rows[2];
    if (!third) throw new Error("fewer than three rows");
    fireEvent.click(third);
    const id = third.getAttribute("data-message-id");
    const windows = vi.spyOn(transport, "viewWindow");
    act(() => {
      transport.emit({ kind: "MessagesChanged", view_ids: [opened.at(-1) ?? -1] });
    });
    await waitFor(() => {
      expect(windows).toHaveBeenCalled();
    });
    const selected = await screen.findByRole("option", { selected: true });
    expect(selected.getAttribute("data-message-id")).toBe(id);
  });

  it("marks when a view's first rows are on screen, once per view", async () => {
    const mark = vi.spyOn(performance, "mark");
    renderWithCore(<MessageList spec={workInbox} options={defaultViewOptions} {...noSelection} />);
    await screen.findAllByRole("option");
    await waitFor(() => {
      expect(mark).toHaveBeenCalledWith(FIRST_ROWS_MARK, expect.anything());
    });
    expect(mark.mock.calls.filter(([name]) => name === FIRST_ROWS_MARK)).toHaveLength(1);
    mark.mockRestore();
  });
});
