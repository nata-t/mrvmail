import { act, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { createMockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { createTabsStore } from "../tabs.store";
import { testRegistry } from "../tabs.test-registry";
import { useSessionPersistence } from "./use-session-persistence";

const registry = testRegistry();
const first = { type: "mail", state: { folderId: 105, first: true } };

function setup(transport = createMockTransport()) {
  const store = createTabsStore(registry);
  function Session() {
    const ready = useSessionPersistence({ first, store, registry });
    return <p>{ready ? "ready" : "restoring"}</p>;
  }
  const view = renderWithCore(<Session />, transport);
  return { store, transport, view };
}

const types = (store: ReturnType<typeof createTabsStore>) =>
  store.getState().tabs.map((tab) => tab.type);

describe("useSessionPersistence", () => {
  it("restores the saved tabs and the selected one", async () => {
    const transport = createMockTransport();
    await transport.settingsSet("app", "ui.tabs", {
      rev: 1,
      selectedIndex: 1,
      tabs: [first, { type: "message", state: { messageId: 7 } }],
    });
    const { store, view } = setup(transport);
    await waitFor(() => {
      expect(view.container).toHaveTextContent("ready");
    });
    expect(types(store)).toEqual(["mail", "message"]);
    expect(store.getState().activeId).toBe(store.getState().tabs[1]?.id);
  });

  // test_bad_session_file_simple: a broken session starts the app with defaults.
  it("starts with just the first mail tab when the saved session is garbage", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const transport = createMockTransport();
    await transport.settingsSet("app", "ui.tabs", "BAD SESSION FILE");
    const { store, view } = setup(transport);
    await waitFor(() => {
      expect(view.container).toHaveTextContent("ready");
    });
    expect(types(store)).toEqual(["mail"]);
  });

  it("saves the tabs after a change, never before the restore", async () => {
    const transport = createMockTransport();
    const save = vi.spyOn(transport, "settingsSet");
    const { store, view } = setup(transport);
    await waitFor(() => {
      expect(view.container).toHaveTextContent("ready");
    });
    expect(save).not.toHaveBeenCalled();
    act(() => {
      store.getState().open({ type: "message", state: { messageId: 3 } });
    });
    await waitFor(
      () => {
        expect(save).toHaveBeenCalledWith("app", "ui.tabs", {
          rev: 1,
          selectedIndex: 1,
          tabs: [first, { type: "message", state: { messageId: 3 } }],
        });
      },
      { timeout: 2000 },
    );
  });

  it("saves at once when the page goes away", async () => {
    const transport = createMockTransport();
    const save = vi.spyOn(transport, "settingsSet");
    const { store, view } = setup(transport);
    await waitFor(() => {
      expect(view.container).toHaveTextContent("ready");
    });
    act(() => {
      store.getState().open({ type: "message", state: { messageId: 4 } });
      window.dispatchEvent(new Event("pagehide"));
    });
    expect(save).toHaveBeenCalledOnce();
  });
});
