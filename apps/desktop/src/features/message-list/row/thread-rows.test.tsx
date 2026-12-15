import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import {
  createMockTransport,
  MessageFlag,
  type MessageRow,
  type ViewRow,
} from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { MessageList } from "../message-list";
import { defaultViewOptions } from "../message-list.queries";
import { fromRows, MessageRows } from "../message-rows";

function message(id: number): MessageRow {
  const base = { id, thread_id: 7, date: 0, sender: null, sender_name: `Sender ${String(id)}` };
  return {
    ...base,
    recipients: null,
    subject: `Subject ${String(id)}`,
    snippet: null,
    flags: MessageFlag.Read,
    has_attachments: false,
  };
}

function renderRows(rows: ViewRow[], extra: Partial<Parameters<typeof MessageRows>[0]> = {}) {
  render(
    <MessageRows
      {...fromRows(rows)}
      selectedId={null}
      onSelect={() => undefined}
      now={0}
      {...extra}
    />,
  );
}

const thread = (expanded: boolean): ViewRow => ({
  kind: "Thread",
  thread_id: 7,
  newest: message(3),
  message_count: 3,
  unread_count: 0,
  expanded,
});

describe("thread rows", () => {
  it("open with their toggle, without selecting the row", () => {
    const onToggleThread = vi.fn();
    const onSelect = vi.fn();
    renderRows([thread(false)], {
      onToggleThread,
      onSelect,
      view: { sort: "Date", grouping: "Threaded" },
    });
    const toggle = screen.getByRole("button", { name: "Expand thread" });
    expect(toggle).toHaveAttribute("aria-expanded", "false");
    fireEvent.click(toggle);
    expect(onToggleThread).toHaveBeenCalledWith(7, true);
    expect(onSelect).not.toHaveBeenCalled();
  });

  it("show their messages indented below an open thread", () => {
    const rows: ViewRow[] = [thread(true), { kind: "Message", ...message(1) }];
    renderRows(rows, { view: { sort: "Date", grouping: "Threaded" } });
    expect(screen.getByRole("button", { name: "Collapse thread" })).toBeInTheDocument();
    const child = screen.getByRole("option", { name: /Sender 1/ });
    expect(within(child).getByText("Sender 1").parentElement).toHaveClass("ps-5");
  });
});

describe("group headings", () => {
  it("name their group and count it, and can't be selected", () => {
    const rows: ViewRow[] = [
      { kind: "GroupHeader", key: "today", message_count: 1 },
      { kind: "Message", ...message(1) },
    ];
    renderRows(rows, { view: { sort: "Date", grouping: "GroupedBySort" } });
    const heading = screen.getByText("Today").parentElement;
    expect(heading).toHaveAttribute("data-slot", "group-header");
    expect(heading).toHaveTextContent("Today1");
    expect(screen.getAllByRole("option")).toHaveLength(1);
  });
});

describe("threads in a live view", () => {
  it("asks the core to open a thread, then shows its messages", async () => {
    const transport = createMockTransport();
    const setThread = vi.spyOn(transport, "setThreadExpanded");
    renderWithCore(
      <MessageList
        spec={{ kind: "Folder", value: 105 }}
        options={{ ...defaultViewOptions, grouping: "Threaded" }}
        selectedId={null}
        onSelect={() => undefined}
      />,
      transport,
    );
    const [toggle] = await screen.findAllByRole("button", { name: "Expand thread" });
    if (!toggle) throw new Error("no thread to open");
    expect(document.querySelector(".ps-5")).toBeNull();
    fireEvent.click(toggle);
    expect(setThread).toHaveBeenCalledOnce();
    // The thread's messages now follow it, set in.
    await waitFor(() => {
      expect(document.querySelector(".ps-5")).not.toBeNull();
    });
    expect(screen.getByRole("button", { name: "Collapse thread" })).toBeInTheDocument();
  });
});
