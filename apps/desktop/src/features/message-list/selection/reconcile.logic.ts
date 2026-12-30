import type { MessageRow } from "@/shared/core-client";

import { rowContent } from "../row/row-props.logic";
import type { IndexedRow } from "../use-message-window";

/** The selected message and where its row was. */
export interface Selection {
  id: number | null;
  index: number | null;
}

/** The loaded rows of a view and its size, after a change. */
export interface LoadedWindow {
  rows: readonly IndexedRow[];
  total: number;
}

function messageAt(rows: readonly IndexedRow[], index: number): MessageRow | null {
  const row = rows.find((entry) => entry.index === index)?.row;
  return row ? (rowContent(row)?.message ?? null) : null;
}

/** The first message row at or after `index`, else the last one before it. */
function nearestMessage(window: LoadedWindow, index: number): Selection | null {
  const ordered = [...window.rows].sort((a, b) => a.index - b.index);
  const hasMessage = (entry: IndexedRow) => messageAt(ordered, entry.index) !== null;
  const after = ordered.find((entry) => entry.index >= index && hasMessage(entry));
  const before = ordered.filter((entry) => entry.index < index && hasMessage(entry)).at(-1);
  const pick = after ?? before;
  const message = pick ? messageAt(ordered, pick.index) : null;
  return pick && message ? { id: message.id, index: pick.index } : null;
}

// ANCHOR: reconcile_selection
/**
 * The selection after a live change. A selected message still in the view
 * keeps the selection (only its index moves). One that left it (moved or
 * expunged elsewhere) hands the selection to the row now at its old index,
 * as Thunderbird selects the next message after a delete. While the rows
 * around the old index aren't loaded, nothing can be said: it stays.
 */
export function reconcileSelection(prev: Selection, window: LoadedWindow): Selection {
  if (prev.id === null) return prev;
  const still = window.rows.find(({ row }) => rowContent(row)?.message.id === prev.id);
  if (still) return { id: prev.id, index: still.index };
  if (prev.index === null) return prev;
  if (window.total === 0) return { id: null, index: null };
  const target = Math.min(prev.index, window.total - 1);
  const covered = window.rows.some((entry) => entry.index === target);
  if (!covered) return prev;
  return nearestMessage(window, target) ?? { id: null, index: null };
}
// ANCHOR_END: reconcile_selection
