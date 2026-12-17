import type { Transport } from "./transport";

/**
 * Reader windows in browser mode: a new browser tab at the same URL a
 * Tauri reader window loads; elsewhere (tests) only recorded.
 */
export function windowCalls(openTabs: boolean): Pick<Transport, "openReaderWindow"> & {
  windows: number[];
} {
  const windows: number[] = [];
  return {
    windows,
    openReaderWindow: (messageId) => {
      windows.push(messageId);
      if (openTabs) window.open(`/?window=reader&message=${String(messageId)}`, "_blank");
      return Promise.resolve();
    },
  };
}
