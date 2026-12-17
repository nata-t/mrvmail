import { act, render, screen } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";

import { MessageFlag, type MessageRow, type ViewRow } from "@/shared/core-client";
import { createCommandRegistry } from "@/shared/keyboard";

import { registerListCommands } from "./message-list.commands";
import { fromRows, MessageRows, type MessageOpener } from "./message-rows";

function message(id: number, unread: boolean): MessageRow {
  const base = { id, thread_id: id, date: 0, sender: null, sender_name: `Sender ${String(id)}` };
  const flags = unread ? 0 : MessageFlag.Read;
  return {
    ...base,
    recipients: null,
    subject: `Subject ${String(id)}`,
    snippet: null,
    flags,
    has_attachments: false,
  };
}

// 1 read, 2 unread, 3 read, 4 unread
const rows: ViewRow[] = [1, 2, 3, 4].map((id) => ({
  kind: "Message",
  ...message(id, id % 2 === 0),
}));

function setup(
  active: boolean,
  onOpen: MessageOpener = vi.fn(),
  onSetAllThreads: (expanded: boolean) => void = vi.fn(),
) {
  const commands = createCommandRegistry();
  registerListCommands(commands);
  function List() {
    const [selected, setSelected] = useState<number | null>(1);
    return (
      <MessageRows
        {...fromRows(rows)}
        selectedId={selected}
        onSelect={(picked) => {
          setSelected(picked.id);
        }}
        onOpen={onOpen}
        onSetAllThreads={onSetAllThreads}
        active={active}
        now={0}
      />
    );
  }
  render(<List />);
  const run = (id: string) => {
    let ran = false;
    act(() => {
      ran = commands.run(id, { contexts: ["mail"] });
    });
    return ran;
  };
  const selected = () => screen.getByRole("option", { selected: true }).textContent;
  return { run, selected };
}

describe("list commands", () => {
  it("list.next and list.previous move the selection", () => {
    const { run, selected } = setup(true);
    run("list.next");
    expect(selected()).toContain("Sender 2");
    run("list.previous");
    expect(selected()).toContain("Sender 1");
  });

  it("list.nextUnread wraps, list.previousUnread doesn't", () => {
    const { run, selected } = setup(true);
    run("list.nextUnread");
    run("list.nextUnread");
    expect(selected()).toContain("Sender 4");
    run("list.nextUnread");
    expect(selected()).toContain("Sender 2");
    run("list.previousUnread");
    expect(selected()).toContain("Sender 2");
  });

  it("message.openInTab opens the selected message", () => {
    const onOpen = vi.fn();
    const { run } = setup(true, onOpen);
    run("message.openInTab");
    expect(onOpen).toHaveBeenCalledWith(expect.objectContaining({ id: 1 }), {
      background: false,
      conversation: false,
    });
  });

  it("message.openInWindow opens the selected message in a window", () => {
    const onOpen = vi.fn();
    const { run } = setup(true, onOpen);
    run("message.openInWindow");
    expect(onOpen).toHaveBeenCalledWith(expect.objectContaining({ id: 1 }), {
      background: false,
      window: true,
    });
  });

  it("message.openConversation opens the selected message's conversation", () => {
    const onOpen = vi.fn();
    const { run } = setup(true, onOpen);
    run("message.openConversation");
    expect(onOpen).toHaveBeenCalledWith(expect.objectContaining({ id: 1 }), {
      background: false,
      conversation: true,
    });
  });

  it("list.expandAllThreads and list.collapseAllThreads open and close every thread", () => {
    const onSetAllThreads = vi.fn();
    const { run } = setup(true, vi.fn(), onSetAllThreads);
    run("list.expandAllThreads");
    run("list.collapseAllThreads");
    expect(onSetAllThreads.mock.calls).toEqual([[true], [false]]);
  });

  it("does nothing for a list whose tab is hidden", () => {
    const { run, selected } = setup(false);
    expect(run("list.next")).toBe(false);
    expect(selected()).toContain("Sender 1");
  });
});
