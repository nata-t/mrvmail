import { QueryClientProvider } from "@tanstack/react-query";
import { act, renderHook, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";

import {
  CoreEventBridge,
  createMockTransport,
  createQueryClient,
  TransportProvider,
  type MockTransport,
} from "@/shared/core-client";

import { usePaneSizes } from "./use-pane-sizes";

/** A fresh cache over the same transport: what a restart sees. */
async function startApp(transport: MockTransport) {
  const wrapper = ({ children }: { children: ReactNode }) => (
    <TransportProvider transport={transport}>
      <QueryClientProvider client={createQueryClient()}>
        <CoreEventBridge />
        {children}
      </QueryClientProvider>
    </TransportProvider>
  );
  const app = renderHook(() => usePaneSizes(), { wrapper });
  await waitFor(() => {
    expect(app.result.current.isLoading).toBe(false);
  });
  return app;
}

describe("usePaneSizes", () => {
  it("starts with the defaults", async () => {
    const { result } = await startApp(createMockTransport());
    expect(result.current.sizes).toEqual({ sidebarWidth: null, listWidth: null, listHeight: null });
  });

  // Thunderbird's test_message_pane_width_persistence: move the divider, restart, same width.
  it("keeps a dragged list width across a restart", async () => {
    const transport = createMockTransport();
    const first = await startApp(transport);
    act(() => {
      first.result.current.resized("listWidth", 412.4);
    });
    await waitFor(async () => {
      expect(await transport.settingsGet("app", "ui.panes")).toMatchObject({ listWidth: 412 });
    });
    first.unmount();
    const again = await startApp(transport);
    expect(again.result.current.sizes.listWidth).toBe(412);
  });

  // ...and test_message_pane_height_persistence, for the stacked layout. Closing
  // before the delay runs out still saves.
  it("keeps the list height and the sidebar width when closed right away", async () => {
    const transport = createMockTransport();
    const first = await startApp(transport);
    act(() => {
      first.result.current.resized("listHeight", 300);
      first.result.current.resized("sidebarWidth", 280);
    });
    first.unmount();
    const again = await startApp(transport);
    expect(again.result.current.sizes).toEqual({
      sidebarWidth: 280,
      listWidth: null,
      listHeight: 300,
    });
  });

  it("saves once, 300 ms after the last resize", async () => {
    const transport = createMockTransport();
    const save = vi.spyOn(transport, "settingsSet");
    const { result } = await startApp(transport);
    act(() => {
      result.current.resized("listWidth", 400);
      result.current.resized("listWidth", 420);
    });
    expect(save).not.toHaveBeenCalled();
    await waitFor(() => {
      expect(save).toHaveBeenCalledOnce();
    });
    expect(save).toHaveBeenCalledWith("app", "ui.panes", {
      sidebarWidth: null,
      listWidth: 420,
      listHeight: null,
    });
  });

  it("falls back to the defaults when the saved sizes are garbage", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const transport = createMockTransport();
    await transport.settingsSet("app", "ui.panes", { listWidth: "wide" });
    const { result } = await startApp(transport);
    expect(result.current.sizes.listWidth).toBeNull();
  });
});
