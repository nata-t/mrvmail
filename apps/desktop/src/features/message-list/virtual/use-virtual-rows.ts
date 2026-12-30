import { useVirtualizer } from "@tanstack/react-virtual";
import { useLayoutEffect, useState, type RefObject } from "react";

/** Rows rendered beyond each edge of the viewport. */
export const OVERSCAN = 10;
/** Until the CSS has been read: the comfortable `--row-height`. */
const FALLBACK_ROW_HEIGHT = 40;
/** The `<html>` attributes that change `--row-height` (theme-provider.tsx). */
const DENSITY_ATTRIBUTES = ["data-density", "data-font-scale"];
/** A guess at the list's size until it is measured: enough rows to fill a window. */
const INITIAL_RECT = { width: 1024, height: 960 };

/** `--row-height` as the element sees it (density changes it), in px. */
export function readRowHeight(element: Element | null): number {
  if (!element) return FALLBACK_ROW_HEIGHT;
  const value = parseFloat(getComputedStyle(element).getPropertyValue("--row-height"));
  return Number.isFinite(value) && value > 0 ? value : FALLBACK_ROW_HEIGHT;
}

/** The row height, read once and again whenever the density changes. */
function useRowHeight(scrollRef: RefObject<HTMLElement | null>): number {
  const [rowHeight, setRowHeight] = useState(FALLBACK_ROW_HEIGHT);
  useLayoutEffect(() => {
    const read = () => {
      setRowHeight(readRowHeight(scrollRef.current));
    };
    read();
    const observer = new MutationObserver(read);
    observer.observe(document.documentElement, { attributeFilter: DENSITY_ATTRIBUTES });
    return () => {
      observer.disconnect();
    };
  }, [scrollRef]);
  return rowHeight;
}

// ANCHOR: use_virtual_rows
/**
 * Only the rows near the viewport exist in the DOM. Every row has the same
 * height (`--row-height`), so positions are arithmetic and nothing is measured.
 * `getItemKey` keys rows by what they show, so an insert above moves rows
 * instead of redrawing them (10.6.2); by default rows are keyed by index.
 */
export function useVirtualRows(
  count: number,
  scrollRef: RefObject<HTMLDivElement | null>,
  getItemKey?: (index: number) => string,
) {
  const rowHeight = useRowHeight(scrollRef);
  // The virtualizer is a mutable object that re-renders this hook itself, so
  // the React Compiler leaving it unmemoized is what it needs.
  // eslint-disable-next-line react-hooks/incompatible-library -- TanStack Virtual, by design
  const virtualizer = useVirtualizer({
    count,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => rowHeight,
    ...(getItemKey ? { getItemKey } : {}),
    overscan: OVERSCAN,
    // Rows show before the first measurement (and in tests, which never lay out).
    initialRect: INITIAL_RECT,
  });
  useLayoutEffect(() => {
    // A new height moves every row: drop the cached positions.
    virtualizer.measure();
  }, [virtualizer, rowHeight]);
  return virtualizer;
}
// ANCHOR_END: use_virtual_rows
