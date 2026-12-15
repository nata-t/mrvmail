import type {
  MessageRow,
  SortColumn,
  ThreadRow,
  ViewOptions,
  ViewRow,
  ViewSpec,
} from "../bindings";
import { hasFlag, MessageFlag } from "../mail-flags";
import { withGroupHeaders } from "./demo-groups.logic";
import type { DemoMessage } from "./demo-mail.fixtures";

type Compare = (a: MessageRow, b: MessageRow) => number;

const collator = new Intl.Collator(undefined, { sensitivity: "base" });

/** Which demo messages a spec selects (`LiveView` filters, in memory). */
export function matchesSpec(message: DemoMessage, spec: ViewSpec): boolean {
  const { row } = message;
  switch (spec.kind) {
    case "Folder":
      return message.folderId === spec.value;
    case "Folders":
      return spec.value.includes(message.folderId);
    case "Tag":
      return false; // the demo mailbox has no tags
    case "Unread":
      return !hasFlag(row.flags, MessageFlag.Read);
    case "Flagged":
      return hasFlag(row.flags, MessageFlag.Marked);
    case "DateRange":
      return row.date >= spec.value.start && row.date < spec.value.end;
    case "Thread":
      return row.thread_id === spec.value;
  }
}

/** Subjects sort without reply prefixes, as `subject_key` does in Phase 4. */
function subjectKey(subject: string | null): string {
  return (subject ?? "").replace(/^((re|fwd?):\s*)+/i, "");
}

function text(a: string | null, b: string | null): number {
  return collator.compare(a ?? "", b ?? "");
}

/** Ascending order per column, as Panorama's `ORDER BY` puts it. */
function compareColumn(column: SortColumn): Compare {
  switch (column) {
    case "Date":
      return (a, b) => a.date - b.date;
    case "Subject":
      return (a, b) => text(subjectKey(a.subject), subjectKey(b.subject));
    case "Sender":
      return (a, b) => text(a.sender_name ?? a.sender, b.sender_name ?? b.sender);
    case "Recipients":
      return (a, b) => text(a.recipients, b.recipients);
    case "ReadFlag": // unread first
      return (a, b) => (a.flags & MessageFlag.Read) - (b.flags & MessageFlag.Read);
    case "MarkedFlag": // starred first
      return (a, b) => (b.flags & MessageFlag.Marked) - (a.flags & MessageFlag.Marked);
  }
}

function comparator(options: ViewOptions): Compare {
  const primary = compareColumn(options.sort);
  const direction = options.descending ? -1 : 1;
  return (a, b) => direction * (primary(a, b) || a.date - b.date || a.id - b.id);
}

function threadRows(rows: MessageRow[], compare: Compare): ViewRow[] {
  const threads = new Map<number, MessageRow[]>();
  for (const row of rows) {
    const key = row.thread_id ?? -row.id;
    threads.set(key, [...(threads.get(key) ?? []), row]);
  }
  const summaries: ThreadRow[] = [...threads.values()].map((members) => {
    const newest = members.reduce((a, b) => (b.date > a.date ? b : a));
    const unread = members.filter((m) => !hasFlag(m.flags, MessageFlag.Read)).length;
    return {
      thread_id: newest.thread_id ?? -newest.id,
      newest,
      message_count: members.length,
      unread_count: unread,
      expanded: false,
    };
  });
  summaries.sort((a, b) => compare(a.newest, b.newest));
  return summaries.map((thread) => ({ kind: "Thread", ...thread }));
}

// ANCHOR: build_view_rows
/**
 * The rows a view shows. A conversation (`Thread`) always reads oldest first,
 * as `initWithConversation` forces. `GroupedBySort` adds a heading before
 * each group, as the core does (`with_group_headers`).
 */
export function buildViewRows(
  messages: DemoMessage[],
  spec: ViewSpec,
  options: ViewOptions,
  now: number = Date.now(),
): ViewRow[] {
  const effective: ViewOptions =
    spec.kind === "Thread"
      ? { ...options, sort: "Date", descending: false, grouping: "Unthreaded" }
      : options;
  const rows = messages.filter((m) => matchesSpec(m, spec)).map((m) => m.row);
  const compare = comparator(effective);
  if (effective.grouping === "Threaded") {
    return threadRows(rows, compare);
  }
  if (effective.grouping === "GroupedBySort") {
    return withGroupHeaders(rows.sort(compare), effective.sort, now);
  }
  return rows.sort(compare).map((row) => ({ kind: "Message", ...row }));
}
// ANCHOR_END: build_view_rows
