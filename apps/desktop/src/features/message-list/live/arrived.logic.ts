import type { IndexedRow } from "../use-message-window";
import { rowMessageId } from "./anchor.logic";

// ANCHOR: arrived_above
/**
 * The messages that arrived at the top of a list: the rows above the first
 * one it held before. Rows loaded later by scrolling are below it, so they
 * never count.
 */
export function arrivedAbove(
  before: readonly IndexedRow[],
  after: readonly IndexedRow[],
): ReadonlySet<number> {
  const held = new Set(before.map(({ row }) => rowMessageId(row)));
  const arrived = new Set<number>();
  for (const { row } of [...after].sort((a, b) => a.index - b.index)) {
    const id = rowMessageId(row);
    if (id === null) continue;
    if (held.has(id)) break;
    arrived.add(id);
  }
  return arrived;
}
// ANCHOR_END: arrived_above
