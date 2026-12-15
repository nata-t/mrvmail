/** Rows fetched per request (`view_window`). */
export const PAGE_SIZE = 100;

/** Rows `start` to `end`, both included, as the virtualizer reports them. */
export interface RowRange {
  start: number;
  end: number;
}

// ANCHOR: pages_for
/**
 * The pages to have loaded for `range` in a list of `total` rows: every page
 * the range touches, plus the next one as a buffer, so rows are usually ready
 * before they scroll into view. Thunderbird's tree view keeps a tolerance
 * buffer the same way (`tree-view.mjs`, `_toleranceSize`).
 */
export function pagesFor(range: RowRange, total: number, pageSize = PAGE_SIZE): number[] {
  if (total <= 0 || range.end < range.start) return [];
  const first = Math.floor(Math.max(0, range.start) / pageSize);
  const last = Math.floor(Math.min(range.end, total - 1) / pageSize);
  const pages: number[] = [];
  for (let page = first; page <= last; page += 1) pages.push(page);
  if ((last + 1) * pageSize < total) pages.push(last + 1);
  return pages;
}
// ANCHOR_END: pages_for

/** Which page holds row `index`, and where in it. */
export function locate(index: number, pageSize = PAGE_SIZE): { page: number; slot: number } {
  return { page: Math.floor(index / pageSize), slot: index % pageSize };
}
