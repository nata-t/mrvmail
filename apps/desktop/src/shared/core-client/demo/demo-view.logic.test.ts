import { describe, expect, it } from "vitest";

import type { MessageRow, ViewOptions, ViewRow } from "../bindings";
import { MessageFlag } from "../mail-flags";
import { DEMO_MESSAGE_COUNT, generateDemoMessages, type DemoMessage } from "./demo-mail.fixtures";
import { buildViewRows } from "./demo-view.logic";

function message(id: number, patch: Partial<MessageRow>): DemoMessage {
  const row: MessageRow = {
    id,
    thread_id: id,
    date: id * 1000,
    sender: null,
    sender_name: null,
    recipients: null,
    subject: null,
    snippet: null,
    flags: MessageFlag.Read,
    has_attachments: false,
    ...patch,
  };
  return { folderId: 1, row };
}

const ascending = (sort: ViewOptions["sort"]): ViewOptions => ({
  sort,
  descending: false,
  grouping: "Unthreaded",
});
const ids = (rows: ViewRow[]) => rows.map((row) => (row.kind === "Message" ? row.id : -1));
const folder = { kind: "Folder", value: 1 } as const;

describe("buildViewRows", () => {
  it("sorts subjects without reply prefixes and ignoring case", () => {
    const messages = [
      message(1, { subject: "Re: banana" }),
      message(2, { subject: "apple" }),
      message(3, { subject: "Cherry" }),
    ];
    expect(ids(buildViewRows(messages, folder, ascending("Subject")))).toEqual([2, 1, 3]);
  });

  it("puts unread first for ReadFlag and starred first for MarkedFlag when ascending", () => {
    const messages = [
      message(1, {}),
      message(2, { flags: 0 }),
      message(3, { flags: MessageFlag.Marked }),
    ];
    expect(ids(buildViewRows(messages, folder, ascending("ReadFlag")))).toEqual([2, 3, 1]);
    expect(ids(buildViewRows(messages, folder, ascending("MarkedFlag")))[0]).toBe(3);
  });

  it("shows a conversation oldest first whatever the options say", () => {
    const messages = [
      message(1, { thread_id: 9 }),
      message(2, { thread_id: 9 }),
      message(3, { thread_id: 4 }),
    ];
    const newestFirst: ViewOptions = { sort: "Subject", descending: true, grouping: "Threaded" };
    expect(ids(buildViewRows(messages, { kind: "Thread", value: 9 }, newestFirst))).toEqual([1, 2]);
  });

  it("filters unread, starred and date ranges", () => {
    const messages = [
      message(1, { flags: 0 }),
      message(2, { flags: MessageFlag.Marked }),
      message(3, {}),
    ];
    expect(ids(buildViewRows(messages, { kind: "Unread" }, ascending("Date")))).toEqual([1, 2]);
    expect(ids(buildViewRows(messages, { kind: "Flagged" }, ascending("Date")))).toEqual([2]);
    const range = { kind: "DateRange", value: { start: 2000, end: 3000 } } as const;
    expect(ids(buildViewRows(messages, range, ascending("Date")))).toEqual([2]);
  });
});

describe("generateDemoMessages", () => {
  it("makes the same 2,000 messages from the same seed", () => {
    const first = generateDemoMessages();
    expect(first).toHaveLength(DEMO_MESSAGE_COUNT);
    expect(generateDemoMessages()).toEqual(first);
  });

  it("gives replies their thread's subject with a Re: prefix", () => {
    const messages = generateDemoMessages().map((m) => m.row);
    const reply = messages.find((row) => row.subject?.startsWith("Re: "));
    const original = messages.find(
      (row) => row.thread_id === reply?.thread_id && row.id !== reply.id,
    );
    expect(reply?.subject).toBe(`Re: ${original?.subject?.replace(/^Re: /, "") ?? ""}`);
  });
});
