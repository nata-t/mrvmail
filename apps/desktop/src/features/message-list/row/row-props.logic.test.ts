import { describe, expect, it } from "vitest";

import { MessageFlag, type MessageRow } from "@/shared/core-client";

import { rowContent } from "./row-props.logic";

const message: MessageRow = {
  id: 1,
  thread_id: 9,
  date: 0,
  sender: null,
  sender_name: null,
  recipients: null,
  subject: null,
  snippet: null,
  flags: 0,
  has_attachments: false,
};

describe("rowContent", () => {
  it("reads unread from the message's Read flag", () => {
    expect(rowContent({ kind: "Message", ...message })?.unread).toBe(true);
    expect(rowContent({ kind: "Message", ...message, flags: MessageFlag.Read })?.unread).toBe(
      false,
    );
  });

  it("draws a thread from its newest message, unread if any message is", () => {
    const thread = {
      kind: "Thread",
      thread_id: 9,
      newest: message,
      message_count: 3,
      unread_count: 1,
      expanded: false,
    } as const;
    expect(rowContent(thread)).toEqual({ message, unread: true, threadCount: 3 });
    expect(rowContent({ ...thread, unread_count: 0 })?.unread).toBe(false);
  });

  it("leaves group headings out", () => {
    expect(rowContent({ kind: "GroupHeader", key: "today", message_count: 2 })).toBeNull();
  });
});
