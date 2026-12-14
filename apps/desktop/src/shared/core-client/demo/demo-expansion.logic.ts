import type { MessageRow, ViewRow } from "../bindings";

/** Which threads are open: all of them or none, with exceptions (as in the core). */
export interface Expansion {
  all: boolean;
  toggled: Set<number>;
}

export function noExpansion(): Expansion {
  return { all: false, toggled: new Set() };
}

export function isExpanded(expansion: Expansion, thread: number): boolean {
  return expansion.all !== expansion.toggled.has(thread);
}

/** Opens or closes one thread. */
export function setExpanded(expansion: Expansion, thread: number, expanded: boolean): void {
  if (expanded === expansion.all) {
    expansion.toggled.delete(thread);
  } else {
    expansion.toggled.add(thread);
  }
}

/**
 * Puts each open thread's messages after its row, oldest first, and marks the
 * row open. `members` are the view's messages, so a thread spanning folders
 * lists only this view's part, as the core does.
 */
export function expandThreads(
  rows: ViewRow[],
  members: MessageRow[],
  expansion: Expansion,
): ViewRow[] {
  return rows.flatMap((row): ViewRow[] => {
    if (row.kind !== "Thread" || !isExpanded(expansion, row.thread_id)) {
      return [row];
    }
    const messages = members
      .filter((m) => (m.thread_id ?? -m.id) === row.thread_id)
      .sort((a, b) => a.date - b.date || a.id - b.id)
      .map((m): ViewRow => ({ kind: "Message", ...m }));
    return [{ ...row, expanded: true }, ...messages];
  });
}
