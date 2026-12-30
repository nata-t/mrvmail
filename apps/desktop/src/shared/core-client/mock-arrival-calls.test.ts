import { describe, expect, it } from "vitest";

import type { CoreEventPayload } from "./bindings";
import { ARRIVAL_FOLDER, rowMessageId } from "./demo/demo-arrivals";
import { createMockTransport } from "./mock-transport";

const newestFirst = { sort: "Date", descending: true, grouping: "Unthreaded" } as const;

describe("mock new mail", () => {
  it("files the message, rebuilds open views and moves their rows down one", async () => {
    const transport = createMockTransport();
    const heard: CoreEventPayload[] = [];
    transport.onEvent((event) => heard.push(event));
    const handle = await transport.openView({ kind: "Folder", value: ARRIVAL_FOLDER }, newestFirst);
    const [first] = (await transport.viewWindow(handle, 0, 1)).rows;
    const anchor = first ? rowMessageId(first) : null;
    if (anchor === null) throw new Error("the Inbox has mail");
    const before = await transport.viewCount(handle);

    transport.deliverMessage();

    expect(heard).toContainEqual({ kind: "MessagesChanged", view_ids: [handle] });
    expect(await transport.viewCount(handle)).toBe(before + 1);
    expect(await transport.viewPosition(handle, anchor)).toBe(1);
    const [arrived] = (await transport.viewWindow(handle, 0, 1)).rows;
    expect(arrived?.kind === "Message" && arrived.subject).toMatch(/^New arrival/);
  });

  it("answers null for a message no row shows", async () => {
    const transport = createMockTransport();
    const handle = await transport.openView({ kind: "Folder", value: ARRIVAL_FOLDER }, newestFirst);
    expect(await transport.viewPosition(handle, -1)).toBeNull();
  });

  it("delivers on Check mail now only when asked to", async () => {
    const quiet = createMockTransport();
    const arriving = createMockTransport({ mailArrives: true });
    for (const transport of [quiet, arriving]) {
      const handle = await transport.openView(
        { kind: "Folder", value: ARRIVAL_FOLDER },
        newestFirst,
      );
      const before = await transport.viewCount(handle);
      await transport.syncNowAll();
      const grew = (await transport.viewCount(handle)) - before;
      expect(grew).toBe(transport === arriving ? 1 : 0);
    }
  });
});
