import type { Grouping, SortColumn, ViewOptions } from "@/shared/core-client";

/** The sort menu's columns, as `sortController` offers them in `about3Pane.js`. */
export const SORT_COLUMNS: readonly { column: SortColumn; label: string }[] = [
  { column: "Date", label: "Date" },
  { column: "Subject", label: "Subject" },
  { column: "Sender", label: "Sender" },
  { column: "Recipients", label: "Recipients" },
  { column: "ReadFlag", label: "Read" },
  { column: "MarkedFlag", label: "Starred" },
];

/** Thunderbird's View > Threads choices: flat, threaded, or grouped by the sort column. */
export const GROUPINGS: readonly { grouping: Grouping; label: string }[] = [
  { grouping: "Unthreaded", label: "Unthreaded" },
  { grouping: "Threaded", label: "Threaded" },
  { grouping: "GroupedBySort", label: "Group by sort" },
];

// ANCHOR: with_sort
/**
 * Sorting by a different column starts ascending, as Thunderbird's
 * `sortThreadPane` does; picking the current column changes nothing.
 */
export function withSort(options: ViewOptions, column: SortColumn): ViewOptions {
  return column === options.sort ? options : { ...options, sort: column, descending: false };
}
// ANCHOR_END: with_sort

export function isSortColumn(value: string): value is SortColumn {
  return SORT_COLUMNS.some((entry) => entry.column === value);
}

export function isGrouping(value: string): value is Grouping {
  return GROUPINGS.some((entry) => entry.grouping === value);
}
