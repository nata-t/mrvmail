/** What selection needs to know about a row: its message and whether it is unread. */
export interface SelectableRow {
  id: number;
  unread: boolean;
}

/** `null` means "stay where you are". */
type Pick = number | null;

function indexOf(rows: readonly SelectableRow[], currentId: number | null): number {
  return currentId === null ? -1 : rows.findIndex((row) => row.id === currentId);
}

// ANCHOR: selection
/** The next row; stays on the last one (`nextMessage` clamps). */
export function selectNext(rows: readonly SelectableRow[], currentId: number | null): Pick {
  const next = rows[indexOf(rows, currentId) + 1];
  return next ? next.id : null;
}

/** The previous row; with nothing selected, the last row. */
export function selectPrevious(rows: readonly SelectableRow[], currentId: number | null): Pick {
  const index = indexOf(rows, currentId);
  const previous = index === -1 ? rows.at(-1) : rows[index - 1];
  return previous ? previous.id : null;
}

/**
 * The next unread row after the current one, wrapping to the top as
 * `nextUnreadMessage` does. Nothing when the only unread row is the current one.
 */
export function selectNextUnread(rows: readonly SelectableRow[], currentId: number | null): Pick {
  const index = indexOf(rows, currentId);
  const after = rows.slice(index + 1).find((row) => row.unread);
  const before = rows.slice(0, Math.max(index, 0)).find((row) => row.unread);
  return (after ?? before)?.id ?? null;
}

/** The previous unread row. It doesn't wrap, as `previousUnreadMessage` doesn't. */
export function selectPreviousUnread(
  rows: readonly SelectableRow[],
  currentId: number | null,
): Pick {
  const index = indexOf(rows, currentId);
  const above = index === -1 ? rows : rows.slice(0, index);
  for (let i = above.length - 1; i >= 0; i -= 1) {
    const row = above[i];
    if (row?.unread) return row.id;
  }
  return null;
}
// ANCHOR_END: selection
