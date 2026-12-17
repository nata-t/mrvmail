import { describe, expect, it } from "vitest";

import { demoMessages } from "./demo/demo-mail-source";
import { createMockTransport } from "./mock-transport";

/** A demo thread with more than one message. */
function longThread(): number {
  const counts = new Map<number, number>();
  for (const { row } of demoMessages()) {
    if (row.thread_id !== null) counts.set(row.thread_id, (counts.get(row.thread_id) ?? 0) + 1);
  }
  const found = [...counts].find(([, count]) => count >= 3);
  if (!found) throw new Error("the demo mailbox has no thread of three");
  return found[0];
}

describe("mock getThread", () => {
  it("returns a conversation oldest first, named after its root", async () => {
    const id = longThread();
    const thread = await createMockTransport().getThread(id);
    expect(thread.thread_id).toBe(id);
    expect(thread.messages.length).toBeGreaterThanOrEqual(3);
    expect(thread.messages.every((m) => m.thread_id === id)).toBe(true);
    const dates = thread.messages.map((m) => m.date);
    expect(dates).toEqual([...dates].sort((a, b) => a - b));
    expect(thread.subject).not.toMatch(/^Re:/);
  });

  it("rejects an unknown thread", async () => {
    await expect(createMockTransport().getThread(999_999)).rejects.toMatchObject({
      error: { kind: "InvalidInput" },
    });
  });
});

describe("mock attachments", () => {
  it("gives messages with attachments two, and others none", async () => {
    const transport = createMockTransport();
    const rows = demoMessages().map((m) => m.row);
    const withFiles = rows.find((r) => r.has_attachments);
    const without = rows.find((r) => !r.has_attachments);
    expect((await transport.getMessage(withFiles?.id ?? 0)).attachments).toHaveLength(2);
    expect((await transport.getMessage(without?.id ?? 0)).attachments).toEqual([]);
  });
});
