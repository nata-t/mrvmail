import type { Virtualizer } from "@tanstack/react-virtual";
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type RefObject } from "react";

import { useOptionalTransport, type ViewHandle, type ViewRow } from "@/shared/core-client";

import type { IndexedRow } from "../use-message-window";
import { anchorAt, computeScrollAdjust, rowMessageId, type ScrollAnchor } from "./anchor.logic";
import { arrivedAbove } from "./arrived.logic";

export interface LiveWindowOptions {
  handle: ViewHandle | undefined;
  virtualizer: Virtualizer<HTMLDivElement, Element>;
  rowAt: (index: number) => ViewRow | undefined;
  loaded: readonly IndexedRow[];
  /** No page or count of the view is being fetched. */
  settled: boolean;
}

/** A live change waiting for its rows; once the refetch has started and settled, they are in. */
interface PendingChange {
  anchor: ScrollAnchor;
  started: boolean;
}

/**
 * Remembers where the list stood whenever the core rebuilds this view, and
 * (at the top) which messages it held, for the slide-in.
 */
function useChangeListener(pending: RefObject<PendingChange | null>, options: LiveWindowOptions) {
  const transport = useOptionalTransport();
  const [seen, setSeen] = useState<readonly IndexedRow[] | null>(null);
  const [changes, setChanges] = useState(0);
  const latest = useRef(options);
  useEffect(() => {
    latest.current = options;
  });
  const { handle } = options;
  useEffect(() => {
    if (handle === undefined || !transport) return;
    return transport.onEvent((event) => {
      if (event.kind !== "MessagesChanged" || !event.view_ids.includes(handle)) return;
      const { virtualizer, rowAt, loaded } = latest.current;
      const top = virtualizer.scrollOffset ?? 0;
      const anchor = anchorAt(top, virtualizer.options.estimateSize(0), rowAt);
      pending.current = anchor ? { anchor, started: false } : null;
      setSeen(top <= 0 ? loaded : null);
      setChanges((count) => count + 1);
    });
  }, [transport, handle, pending]);
  return { seen, changes };
}

// ANCHOR: use_live_window
/** What the list hears from live changes. */
export interface LiveWindow {
  /** Messages that just arrived at the top: they slide in. */
  arrived: ReadonlySet<number>;
  /** Live changes heard for this view so far. */
  changes: number;
}

/**
 * Keeps the list still while the core rebuilds its view (10.6.2). When the
 * refetch settles, the top row is found again (in the loaded rows, or by
 * `view_position`) and the list scrolls by the rows that landed above it, in
 * the same frame. At the top, new rows slide in instead.
 */
export function useLiveWindow(options: LiveWindowOptions): LiveWindow {
  const transport = useOptionalTransport();
  const pending = useRef<PendingChange | null>(null);
  const { seen, changes } = useChangeListener(pending, options);
  const { handle, virtualizer, loaded, settled } = options;
  useLayoutEffect(() => {
    const change = pending.current;
    if (!change || handle === undefined || !transport) return;
    if (!settled) {
      pending.current = { ...change, started: true };
      return;
    }
    if (!change.started) return;
    pending.current = null;
    const scrollBy = (index: number | null) => {
      const rowHeight = virtualizer.options.estimateSize(0);
      const delta = computeScrollAdjust(change.anchor, index, rowHeight);
      if (delta !== 0) virtualizer.scrollToOffset((virtualizer.scrollOffset ?? 0) + delta);
    };
    const found = loaded.find(({ row }) => rowMessageId(row) === change.anchor.messageId);
    if (found) scrollBy(found.index);
    else void transport.viewPosition(handle, change.anchor.messageId).then(scrollBy, () => null);
  }, [transport, handle, virtualizer, loaded, settled]);
  const arrived = useMemo(
    () => (settled && seen ? arrivedAbove(seen, loaded) : new Set<number>()),
    [settled, seen, loaded],
  );
  return { arrived, changes };
}
// ANCHOR_END: use_live_window
