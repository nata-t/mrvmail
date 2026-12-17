import { describe, expect, it } from "vitest";

import { MessageFlag, type MessageRow } from "@/shared/core-client";

import { foldLabel, initialExpanded, threadItems, type ThreadItem } from "./thread-view.logic";

function message(id: number, read = true): MessageRow {
  return {
    id,
    thread_id: 1,
    date: id * 1000,
    sender: null,
    sender_name: null,
    recipients: null,
    subject: null,
    snippet: null,
    flags: read ? MessageFlag.Read : 0,
    has_attachments: false,
  };
}

/** `c1` a collapsed card, `E1` an open one, `[2,3,4,5]` a fold. */
function shape(items: ThreadItem[]): string[] {
  return items.map((item) =>
    item.kind === "fold"
      ? `[${item.messages.map((m) => m.id).join(",")}]`
      : `${item.expanded ? "E" : "c"}${String(item.message.id)}`,
  );
}

describe("initialExpanded", () => {
  it("opens unread messages, the newest and the focused one", () => {
    const messages = [message(1), message(2, false), message(3), message(4), message(5)];
    expect([...initialExpanded(messages, 3)].sort()).toEqual([2, 3, 5]);
  });

  it("ignores a focus outside the thread, and handles one message", () => {
    expect([...initialExpanded([message(1)], 9)]).toEqual([1]);
    expect([...initialExpanded([], 1)]).toEqual([]);
  });
});

describe("threadItems", () => {
  it("keeps up to three collapsed read cards in a row", () => {
    const messages = [1, 2, 3, 4].map((id) => message(id));
    expect(shape(threadItems(messages, new Set([4])))).toEqual(["c1", "c2", "c3", "E4"]);
  });

  it("folds four or more into one entry", () => {
    const messages = [1, 2, 3, 4, 5, 6].map((id) => message(id));
    expect(shape(threadItems(messages, new Set([1, 6])))).toEqual(["E1", "[2,3,4,5]", "E6"]);
  });

  it("never folds unread or open cards, which break a run", () => {
    const messages = [
      message(1),
      message(2),
      message(3, false),
      message(4),
      message(5),
      message(6),
    ];
    expect(shape(threadItems(messages, new Set([6])))).toEqual([
      "c1",
      "c2",
      "c3",
      "c4",
      "c5",
      "E6",
    ]);
  });

  it("shows a fold's cards once it is unfolded", () => {
    const messages = [1, 2, 3, 4, 5].map((id) => message(id));
    expect(shape(threadItems(messages, new Set([5]), new Set([1])))).toEqual([
      "c1",
      "c2",
      "c3",
      "c4",
      "E5",
    ]);
  });
});

describe("foldLabel", () => {
  it("counts", () => {
    expect(foldLabel(1)).toBe("1 older message");
    expect(foldLabel(4)).toBe("4 older messages");
  });
});
