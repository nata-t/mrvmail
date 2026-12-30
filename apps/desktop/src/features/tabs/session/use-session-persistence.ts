import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useCallback, useEffect, useRef } from "react";
import { z } from "zod";

import { useSetting, useTransport, type JsonValue } from "@/shared/core-client";

import { tabRegistry, type TabRegistry } from "../tab-registry";
import { useTabsStore } from "../tabs.store";
import type { TabsState } from "../tabs.types";
import { persistTabs, restoreTabs, type FirstTab } from "./session.logic";

/** Quiet time after a tab change before the session is saved. */
export const SESSION_SAVE_DELAY_MS = 500;

export interface SessionOptions {
  first: FirstTab;
  store?: typeof useTabsStore;
  registry?: TabRegistry;
}

/**
 * Runs `save` when the window closes: Tauri's close request, or the page going away.
 * With close to tray on (10.5.4) the core hides the window instead, and it stays.
 */
function useSaveOnClose(save: () => Promise<void>) {
  const transport = useTransport();
  useEffect(() => {
    if (!isTauri()) {
      const onHide = () => void save();
      window.addEventListener("pagehide", onHide);
      return () => {
        window.removeEventListener("pagehide", onHide);
      };
    }
    const closing = getCurrentWindow().onCloseRequested(async (event) => {
      await save();
      if (await transport.closeToTray().catch(() => false)) event.preventDefault();
    });
    return () => {
      void closing.then((stop) => {
        stop();
      });
    };
  }, [save, transport]);
}

// ANCHOR: use_session_persistence
/**
 * Restores the tabs from `ui.tabs` once, then saves them 500 ms after each
 * change and right away when the window closes. Nothing is saved before the
 * restore, so a failed start can't overwrite the last good session
 * (SessionStoreManager's `_restored`). Returns whether the tabs are ready.
 */
export function useSessionPersistence({
  first,
  store = useTabsStore,
  registry = tabRegistry,
}: SessionOptions) {
  const transport = useTransport();
  const [saved, , { isLoading }] = useSetting("ui.tabs", z.unknown(), null);
  const restored = useRef(false);
  const lastJson = useRef("");
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const save = useCallback(async () => {
    clearTimeout(timer.current);
    if (!restored.current) return;
    const session = persistTabs(store.getState(), registry);
    const json = JSON.stringify(session);
    if (json === lastJson.current) return;
    lastJson.current = json;
    await transport.settingsSet("app", "ui.tabs", session as JsonValue);
  }, [store, registry, transport]);
  useEffect(() => {
    if (isLoading || restored.current) return;
    const state: TabsState = restoreTabs(saved, registry, first);
    lastJson.current = JSON.stringify(persistTabs(state, registry));
    restored.current = true;
    store.getState().replace(state);
  }, [isLoading, saved, registry, first, store]);
  useEffect(
    () =>
      store.subscribe(() => {
        clearTimeout(timer.current);
        timer.current = setTimeout(() => void save(), SESSION_SAVE_DELAY_MS);
      }),
    [store, save],
  );
  useSaveOnClose(save);
  return store((state) => state.tabs.length > 0);
}
// ANCHOR_END: use_session_persistence
