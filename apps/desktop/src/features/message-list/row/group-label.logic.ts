import type { SortColumn } from "@/shared/core-client";

/** The core's date-group keys (`date_group.rs`); years arrive as "2025". */
const DATE_LABELS: Record<string, string> = {
  future: "Future",
  today: "Today",
  yesterday: "Yesterday",
  "last-7-days": "Last 7 days",
  "last-14-days": "Last 14 days",
};

// ANCHOR: group_label
/**
 * The words for a group heading. Date groups have fixed names, as in
 * Thunderbird's "Group by sort"; flag groups say what the flag means; other
 * columns show their value, and an empty value a placeholder.
 */
export function groupLabel(key: string, sort: SortColumn): string {
  if (sort === "Date") return DATE_LABELS[key] ?? key;
  if (sort === "ReadFlag") return key === "0" ? "Unread" : "Read";
  // The core sorts starred first with `~flags & 4`: starred is "0".
  if (sort === "MarkedFlag") return key === "0" ? "Starred" : "Not starred";
  if (key === "") return sort === "Subject" ? "(no subject)" : "(none)";
  return key;
}
// ANCHOR_END: group_label
