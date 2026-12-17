import { hasFlag, MessageFlag, type MessageRow } from "@/shared/core-client";

/** Collapsed read cards in a row beyond this many fold into "N older messages". */
export const MAX_COLLAPSED_RUN = 3;

/** One entry in the thread: a card, or a fold standing for several. */
export type ThreadItem =
  | { kind: "card"; message: MessageRow; expanded: boolean }
  | { kind: "fold"; key: number; messages: MessageRow[] };

// ANCHOR: initial_expanded
/** Which cards start open: unread messages, the newest one, and the one the user picked. */
export function initialExpanded(messages: readonly MessageRow[], focusId: number): Set<number> {
  const open = new Set<number>();
  for (const message of messages) {
    if (!hasFlag(message.flags, MessageFlag.Read)) open.add(message.id);
  }
  const last = messages.at(-1);
  if (last) open.add(last.id);
  if (messages.some((m) => m.id === focusId)) open.add(focusId);
  return open;
}
// ANCHOR_END: initial_expanded

// ANCHOR: thread_items
/**
 * The cards in order. A run of more than {@link MAX_COLLAPSED_RUN} collapsed
 * read cards becomes one fold, keyed by its first message's ID, unless
 * `unfolded` has that key.
 */
export function threadItems(
  messages: readonly MessageRow[],
  expanded: ReadonlySet<number>,
  unfolded: ReadonlySet<number> = new Set(),
): ThreadItem[] {
  const items: ThreadItem[] = [];
  let run: MessageRow[] = [];
  const flush = () => {
    const key = run[0]?.id;
    if (key !== undefined && run.length > MAX_COLLAPSED_RUN && !unfolded.has(key)) {
      items.push({ kind: "fold", key, messages: run });
    } else {
      items.push(...run.map((message) => card(message, false)));
    }
    run = [];
  };
  for (const message of messages) {
    const open = expanded.has(message.id);
    if (!open && hasFlag(message.flags, MessageFlag.Read)) {
      run.push(message);
      continue;
    }
    flush();
    items.push(card(message, open));
  }
  flush();
  return items;
}
// ANCHOR_END: thread_items

function card(message: MessageRow, expanded: boolean): ThreadItem {
  return { kind: "card", message, expanded };
}

/** "1 older message", "5 older messages". */
export function foldLabel(count: number): string {
  return count === 1 ? "1 older message" : `${String(count)} older messages`;
}
