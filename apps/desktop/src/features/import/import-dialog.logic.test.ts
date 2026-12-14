import { describe, expect, it } from "vitest";

import type { FolderNode } from "@/shared/core-client";

import { finishedMessage, formatBytes, percent, totalMessages } from "./import-dialog.logic";

function folder(total: number, children: FolderNode[] = []): FolderNode {
  return {
    id: total,
    account_id: 1,
    parent_id: null,
    name: "F",
    flags: 0,
    total_count: total,
    unread_count: 0,
    children,
  };
}

describe("import dialog logic", () => {
  it("turns bytes into a percentage, never past 100", () => {
    expect(percent(0, 0)).toBe(0);
    expect(percent(50, 200)).toBe(25);
    expect(percent(300, 200)).toBe(100);
  });

  it("formats sizes in binary units", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(1536)).toBe("1.5 KB");
    expect(formatBytes(387 * 1024 * 1024)).toBe("387 MB");
  });

  it("counts messages in subfolders too", () => {
    expect(totalMessages([folder(0, [folder(334), folder(12, [folder(15)])])])).toBe(361);
  });

  it("says how many messages arrived, or that none did", () => {
    expect(finishedMessage(100_000, false)).toBe("Imported 100,000 messages into Local Folders");
    expect(finishedMessage(1, false)).toBe("Imported 1 message into Local Folders");
    expect(finishedMessage(0, false)).toBe("No new messages: they were already in Local Folders");
    expect(finishedMessage(2_000, true)).toBe("Import cancelled. Kept 2,000 messages.");
    expect(finishedMessage(0, true)).toBe("Import cancelled.");
  });
});
