import type { MessageRow, SortColumn, ViewRow } from "../bindings";

const FUTURE_GRACE_MS = 30 * 60 * 1000;
/** The core's date bands (`date_group.rs`): days back to each band's local midnight. */
const DATE_BANDS: readonly [number, string][] = [
  [0, "today"],
  [1, "yesterday"],
  [6, "last-7-days"],
  [13, "last-14-days"],
];

function localMidnight(now: number, daysAgo: number): number {
  const day = new Date(now);
  day.setHours(0, 0, 0, 0);
  day.setDate(day.getDate() - daysAgo);
  return day.getTime();
}

/** The core's date group key for a message dated `date` (ms), seen at `now`. */
export function dateGroupKey(date: number, now: number): string {
  if (date > now + FUTURE_GRACE_MS) return "future";
  for (const [daysAgo, key] of DATE_BANDS) {
    if (date >= localMidnight(now, daysAgo)) return key;
  }
  return String(new Date(date).getFullYear());
}

// ANCHOR: demo_group_key
type KeyOf = (row: MessageRow, now: number) => string;

/** The value a "Group by sort" view groups on, per column, as the core's `group_key`. */
const GROUP_KEYS: Record<SortColumn, KeyOf> = {
  Date: (row, now) => dateGroupKey(row.date, now),
  Subject: (row) => (row.subject ?? "").replace(/^(re:\s*)+/i, ""),
  Sender: (row) => row.sender_name ?? row.sender ?? "",
  Recipients: (row) => row.recipients ?? "",
  ReadFlag: (row) => String(row.flags & 1),
  MarkedFlag: (row) => String(~row.flags & 4),
};
// ANCHOR_END: demo_group_key

/** Sorted rows with a heading before each run sharing a group, carrying its size. */
export function withGroupHeaders(
  rows: readonly MessageRow[],
  sort: SortColumn,
  now: number,
): ViewRow[] {
  const out: ViewRow[] = [];
  const headings = new Map<string, { kind: "GroupHeader"; key: string; message_count: number }>();
  let current: string | null = null;
  for (const row of rows) {
    const key = GROUP_KEYS[sort](row, now);
    if (key !== current) {
      const heading = { kind: "GroupHeader" as const, key, message_count: 0 };
      headings.set(key, heading);
      out.push(heading);
      current = key;
    }
    const heading = headings.get(key);
    if (heading) heading.message_count += 1;
    out.push({ kind: "Message", ...row });
  }
  return out;
}
