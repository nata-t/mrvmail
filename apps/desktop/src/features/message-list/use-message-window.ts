import { useQueries, useQuery, type UseQueryResult } from "@tanstack/react-query";
import { useCallback, useMemo, useState } from "react";

import { useTransport, type ViewHandle, type ViewRow, type ViewWindow } from "@/shared/core-client";

import { messageListKeys } from "./message-list.queries";
import { locate, PAGE_SIZE, pagesFor, type RowRange } from "./virtual/virtual-rows.logic";

/** A loaded row and its position in the view. */
export interface IndexedRow {
  index: number;
  row: ViewRow;
}

/** The rows the list can draw now, and what it needs to ask for more. */
export interface MessagePages {
  /** Rows in the view (`view_count`); undefined until it arrives. */
  total: number | undefined;
  /** Row `index`, or undefined while its page loads. */
  rowAt: (index: number) => ViewRow | undefined;
  /** Every loaded row in order, for keyboard selection. */
  loaded: readonly IndexedRow[];
  error: Error | null;
  refetch: () => void;
  /** The list reports which rows are on screen; their pages are fetched. */
  setRange: (range: RowRange) => void;
  /** No page and no count is being fetched (a live change has landed). */
  settled: boolean;
}

function combinePages(pages: readonly number[]) {
  return (results: UseQueryResult<ViewWindow>[]) => {
    const byPage = new Map<number, ViewRow[]>();
    results.forEach((result, i) => {
      const page = pages[i];
      if (page !== undefined && result.data) byPage.set(page, result.data.rows);
    });
    const loaded = [...byPage].flatMap(([page, rows]) =>
      rows.map((row, slot) => ({ index: page * PAGE_SIZE + slot, row })),
    );
    const error = results.find((r) => r.error)?.error ?? null;
    return { byPage, loaded, error, fetching: results.some((r) => r.isFetching) };
  };
}

/** One query per page in `pages`, combined into rows by index. */
function usePages(handle: ViewHandle | null, pages: readonly number[]) {
  const transport = useTransport();
  const view = handle ?? -1;
  const combine = useMemo(() => combinePages(pages), [pages]);
  return useQueries({
    queries: pages.map((page) => ({
      queryKey: messageListKeys.window(view, page),
      queryFn: async () => {
        const window = await transport.viewWindow(view, page * PAGE_SIZE, PAGE_SIZE);
        // The B4 trace matches slow frames to page arrivals (frame-trace.ts).
        performance.mark("mrv:page", { detail: { view, page } });
        return window;
      },
      enabled: handle !== null,
    })),
    combine,
  });
}

// ANCHOR: use_message_window
/**
 * The view's size from `view_count`, and its rows in pages of 100: one query
 * per page the visible rows need, plus the next as a buffer. Pages arrive
 * independently; a row whose page is still loading draws as a skeleton. A
 * live change refetches under the same keys, so the old rows stay until the
 * new ones land: no skeleton flashes (10.6.2).
 */
export function useMessageWindow(handle: ViewHandle | null): MessagePages {
  const transport = useTransport();
  const view = handle ?? -1;
  const [range, setRange] = useState<RowRange>({ start: 0, end: PAGE_SIZE - 1 });
  const count = useQuery({
    queryKey: messageListKeys.count(view),
    queryFn: () => transport.viewCount(view),
    enabled: handle !== null,
  });
  // Until the count arrives, the first two pages are asked for beside it: a
  // view always shows page 0, and waiting for the count first cost a round
  // trip at start-up (B1, B2).
  const total = count.data ?? 2 * PAGE_SIZE;
  const pageKey = pagesFor(range, total).join();
  // `pages` keeps its identity while the same pages are needed, so `combine` does too.
  const pages = useMemo(() => (pageKey === "" ? [] : pageKey.split(",").map(Number)), [pageKey]);
  const { byPage, loaded, error, fetching } = usePages(handle, pages);
  const rowAt = useCallback(
    (index: number) => {
      const { page, slot } = locate(index);
      return byPage.get(page)?.[slot];
    },
    [byPage],
  );
  const refetch = () => {
    void count.refetch();
  };
  const settled = !fetching && !count.isFetching;
  return {
    total: count.data,
    rowAt,
    loaded,
    error: count.error ?? error,
    refetch,
    setRange,
    settled,
  };
}
// ANCHOR_END: use_message_window
