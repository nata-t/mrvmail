import { describe, expect, it } from "vitest";

import { createMockTransport, demoMessages, MessageFlag } from "@/shared/core-client";

import { rowFromDetail } from "./row-from-detail.logic";

describe("rowFromDetail", () => {
  it("keeps what the reader draws from the row", async () => {
    const original = demoMessages()[0]?.row;
    const detail = await createMockTransport().getMessage(original?.id ?? 0);
    const row = rowFromDetail(detail);
    expect(row).toMatchObject({
      id: original?.id,
      thread_id: null,
      date: original?.date,
      subject: original?.subject,
      sender_name: original?.sender_name,
      flags: MessageFlag.Read,
    });
  });
});
