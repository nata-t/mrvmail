import type { ViewRow } from "@/shared/core-client";

/** The row at the top of the list when a live change arrived. */
export interface ScrollAnchor {
  /** The message the row shows (a thread row: its newest). */
  messageId: number;
  /** Its index then. */
  index: number;
  /** How far the list was scrolled then, in px. */
  scrollTop: number;
}

/** The message a row shows, or null for a date heading. */
export function rowMessageId(row: ViewRow | undefined): number | null {
  if (row?.kind === "Message") return row.id;
  if (row?.kind === "Thread") return row.newest.id;
  return null;
}

/**
 * A stable React key per row: by message, so a row inserted above moves the
 * others instead of redrawing them. A thread row and its open newest message
 * show the same message, so threads have keys of their own.
 */
export function rowKey(row: ViewRow | undefined, index: number): string {
  if (row?.kind === "Message") return `m${String(row.id)}`;
  if (row?.kind === "Thread") return `t${String(row.thread_id)}`;
  if (row?.kind === "GroupHeader") return `g${row.key}`;
  return `i${String(index)}`;
}

/** The anchor for a list scrolled to `scrollTop`: its top row, if loaded. */
export function anchorAt(
  scrollTop: number,
  rowHeight: number,
  rowAt: (index: number) => ViewRow | undefined,
): ScrollAnchor | null {
  const index = Math.max(0, Math.floor(scrollTop / rowHeight));
  const messageId = rowMessageId(rowAt(index));
  return messageId === null ? null : { messageId, index, scrollTop };
}

// ANCHOR: compute_scroll_adjust
/**
 * How far to scroll (px) so the anchor row stays where it was after it moved
 * to `newAnchorIndex`. At the top of the list nothing moves: new mail slides
 * in above. Unknown positions leave the list alone.
 */
export function computeScrollAdjust(
  anchor: ScrollAnchor,
  newAnchorIndex: number | null,
  rowHeight: number,
): number {
  if (newAnchorIndex === null || anchor.scrollTop <= 0) return 0;
  return (newAnchorIndex - anchor.index) * rowHeight;
}
// ANCHOR_END: compute_scroll_adjust
