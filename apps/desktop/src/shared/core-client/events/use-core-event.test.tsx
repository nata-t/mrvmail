import { describe, expect, it, vi } from "vitest";

import { renderWithCore } from "@/test/render-with-core";

import { createMockTransport } from "../mock-transport";
import { useCoreEvent } from "./use-core-event";

function Listener({ onChange }: { onChange: (ids: number[]) => void }) {
  useCoreEvent("FolderCountsChanged", (event) => {
    onChange(event.folder_ids);
  });
  return null;
}

describe("useCoreEvent", () => {
  it("hears only its kind, and only while mounted", () => {
    const transport = createMockTransport();
    const onChange = vi.fn();
    const { unmount } = renderWithCore(<Listener onChange={onChange} />, transport);
    transport.emit({ kind: "Started" });
    transport.emit({ kind: "FolderCountsChanged", folder_ids: [105] });
    expect(onChange).toHaveBeenCalledExactlyOnceWith([105]);
    unmount();
    transport.emit({ kind: "FolderCountsChanged", folder_ids: [106] });
    expect(onChange).toHaveBeenCalledOnce();
  });
});
