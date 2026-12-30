import type { Virtualizer } from "@tanstack/react-virtual";
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";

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

/** One live change: where the list stood and what it held when the core rebuilt the view. */
interface LiveChange {
  id: number;
  anchor: ScrollAnchor | null;
  /** The rows loaded then; the change has landed once these are replaced. */
  before: readonly IndexedRow[];
  atTop: boolean;
}

/** What the list hears from live changes. */
export interface LiveWindow {
  /** Messages that just arrived at the top: they slide in. */
  arrived: ReadonlySet<number>;
  /** The latest live change whose rows have landed, or null. */
  landed: number | null;
}

/** Records each `MessagesChanged` for this view, with where the list stood. */
function useLiveChange(options: LiveWindowOptions): LiveChange | null {
  const transport = useOptionalTransport();
  const [change, setChange] = useState<LiveChange | null>(null);
  const latest = useRef(options);
  useEffect(() => {
    latest.current = options;
  });
  const { handle } = options;
  useEffect(() => {
    if (handle === undefined || !transport) return;
    return transport.onEvent((event) => {
      if (event.kind !== "MessagesChanged" || !event.view_ids.includes(handle)) return;
      // Nothing has been refetched yet: these are the rows from before the change.
      const { virtualizer, rowAt, loaded } = latest.current;
      const top = virtualizer.scrollOffset ?? 0;
      const anchor = anchorAt(top, virtualizer.options.estimateSize(0), rowAt);
      setChange((last) => ({ id: (last?.id ?? 0) + 1, anchor, before: loaded, atTop: top <= 0 }));
    });
  }, [transport, handle]);
  return change;
}

// ANCHOR: use_live_window
/**
 * Keeps the list still while the core rebuilds its view (10.6.2). Once the
 * new rows have landed, the top row is found again (in the loaded rows, or by
 * `view_position`) and the list scrolls by the rows that landed above it, in
 * the same frame. At the top, new rows slide in instead.
 */
export function useLiveWindow(options: LiveWindowOptions): LiveWindow {
  const transport = useOptionalTransport();
  const change = useLiveChange(options);
  const { handle, virtualizer, loaded, settled } = options;
  const landed = change !== null && settled && loaded !== change.before ? change : null;
  const adjusted = useRef(0);
  useLayoutEffect(() => {
    const anchor = landed?.anchor;
    if (!landed || !anchor || adjusted.current === landed.id) return;
    adjusted.current = landed.id;
    const scrollBy = (index: number | null) => {
      const delta = computeScrollAdjust(anchor, index, virtualizer.options.estimateSize(0));
      if (delta !== 0) virtualizer.scrollToOffset((virtualizer.scrollOffset ?? 0) + delta);
    };
    const found = loaded.find(({ row }) => rowMessageId(row) === anchor.messageId);
    if (found) scrollBy(found.index);
    else if (handle !== undefined && transport) {
      void transport.viewPosition(handle, anchor.messageId).then(scrollBy, () => null);
    }
  }, [landed, loaded, virtualizer, handle, transport]);
  const arrived = useMemo(
    () => (landed?.atTop ? arrivedAbove(landed.before, loaded) : new Set<number>()),
    [landed, loaded],
  );
  return { arrived, landed: landed?.id ?? null };
}
// ANCHOR_END: use_live_window
