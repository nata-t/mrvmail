// design-ref: inbox-list, row-selected | inbox-list__default__light__01 and reader-split__selected__light__01 (rows on --background, no lines between rows, inset 12 from the pane edge); message-row.tsx in the virtual list
import { useCallback, useEffect, useRef, type KeyboardEvent } from "react";

import type {
  MessageRow as MessageRowData,
  ViewHandle,
  ViewOptions,
  ViewRow,
} from "@/shared/core-client";

import { rowKey, rowMessageId } from "./live/anchor.logic";
import { useLiveWindow } from "./live/use-live-window";
import { useReconcileSelection } from "./selection/use-reconcile-selection";

import { ListRow } from "./row/list-row";
import { rowContent } from "./row/row-props.logic";
import { activeList } from "./selection/active-list";
import { useListActions } from "./selection/use-list-actions";
import type { IndexedRow } from "./use-message-window";
import { useVirtualRows } from "./virtual/use-virtual-rows";
import { VirtualRows } from "./virtual/virtual-rows";
import type { RowRange } from "./virtual/virtual-rows.logic";

export interface MessageRowsProps {
  /** Rows in the view. */
  total: number;
  /** Row `index`, or undefined while its page loads (a skeleton row shows). */
  rowAt: (index: number) => ViewRow | undefined;
  /** The loaded rows in order, for keyboard selection. */
  loaded: readonly IndexedRow[];
  /** Hears which rows are on screen, to fetch their pages. */
  onRange?: ((range: RowRange) => void) | undefined;
  selectedId: number | null;
  onSelect: (message: MessageRowData) => void;
  onOpen?: MessageOpener | undefined;
  /** Whether this list's tab is the visible one: only it answers the list commands. */
  active?: boolean | undefined;
  now: number;
  /** The view's sort and grouping: they name headings and indent thread messages. */
  view?: Pick<ViewOptions, "sort" | "grouping"> | undefined;
  /** Opens or closes one thread. */
  onToggleThread?: ((thread: number, expanded: boolean) => void) | undefined;
  /** Opens or closes every thread (`*` and `\`). */
  onSetAllThreads?: ((expanded: boolean) => void) | undefined;
  /** The open view, when the rows come from one: live changes keep the list still. */
  handle?: ViewHandle | undefined;
  /** No page or count is being fetched. */
  settled?: boolean | undefined;
}

const UNTHREADED = { sort: "Date", grouping: "Unthreaded" } as const;

/** How to open a message: in a tab (behind the current one or not, as its whole conversation or not) or a window. */
export interface OpenOptions {
  background: boolean;
  conversation?: boolean;
  /** A window of its own instead of a tab (Ctrl+O). */
  window?: boolean;
}

/** Opens a message in a tab. */
export type MessageOpener = (message: MessageRowData, options: OpenOptions) => void;

/** `total`, `rowAt` and `loaded` for rows already in memory (tests, previews). */
export function fromRows(rows: readonly ViewRow[]) {
  return {
    total: rows.length,
    rowAt: (index: number) => rows[index],
    loaded: rows.map((row, index) => ({ index, row })),
  };
}

/** Callbacks that keep their identity, so memoized rows don't re-render for them. */
function useStableHandlers({ onSelect, onOpen, onToggleThread }: MessageRowsProps) {
  const latest = useRef({ onSelect, onOpen, onToggleThread });
  useEffect(() => {
    latest.current = { onSelect, onOpen, onToggleThread };
  });
  const select = useCallback((m: MessageRowData) => {
    latest.current.onSelect(m);
  }, []);
  const open = useCallback((m: MessageRowData, background: boolean) => {
    latest.current.onOpen?.(m, { background });
  }, []);
  const toggle = useCallback((thread: number, expanded: boolean) => {
    latest.current.onToggleThread?.(thread, expanded);
  }, []);
  return { select, open, toggle };
}

// ANCHOR: message_rows
/** The rows of a view, virtualized, with single selection; Up and Down move it, and focus follows. */
export function MessageRows(props: MessageRowsProps) {
  const { total, rowAt, onRange, selectedId, active = false, now, view = UNTHREADED } = props;
  const scrollRef = useRef<HTMLDivElement>(null);
  const virtualizer = useVirtualRows(total, scrollRef, (index) => rowKey(rowAt(index), index));
  const { handle, loaded, settled = true } = props;
  const live = useLiveWindow({ handle, virtualizer, rowAt, loaded, settled });
  const focusRow = (index: number) => {
    virtualizer.scrollToIndex(index, { align: "auto" });
    const find = () =>
      scrollRef.current?.querySelector<HTMLElement>(
        `[data-index="${String(index)}"] [role="option"]`,
      );
    // Drawn already: focus now. Just scrolled in: once it has rendered.
    const row = find();
    if (row) row.focus();
    else requestAnimationFrame(() => find()?.focus());
  };
  const reveal = useCallback(
    (index: number) => {
      virtualizer.scrollToIndex(index, { align: "auto" });
    },
    [virtualizer],
  );
  const list = useListActions(props, reveal);
  activeList.useProvide(list.actions, active);
  const handlers = useStableHandlers(props);
  const { select } = handlers;
  useReconcileSelection({
    loaded,
    total,
    selectedId,
    changes: live.changes,
    settled,
    onSelect: select,
  });
  const items = virtualizer.getVirtualItems();
  const first = items[0]?.index ?? 0;
  const last = items.at(-1)?.index ?? 0;
  useEffect(() => {
    onRange?.({ start: first, end: last });
  }, [onRange, first, last]);
  const onKeyDown = (event: KeyboardEvent) => {
    const move = { ArrowDown: list.selection.next, ArrowUp: list.selection.previous }[event.key];
    if (!move) return;
    event.preventDefault();
    const id = move();
    const index = list.positions.get(id ?? -1);
    if (index !== undefined) focusRow(index);
  };
  return (
    <VirtualRows
      virtualizer={virtualizer}
      scrollRef={scrollRef}
      label="Messages"
      onKeyDown={onKeyDown}
      arrived={(index) => live.arrived.has(rowMessageId(rowAt(index)) ?? -1)}
      renderRow={(index) => {
        const row = rowAt(index);
        const id = row ? rowContent(row)?.message.id : undefined;
        const selected = id !== undefined && id === selectedId;
        return (
          <ListRow
            index={index}
            row={row}
            selected={selected}
            focusable={list.anySelected ? selected : index === 0}
            now={now}
            sort={view.sort}
            threaded={view.grouping === "Threaded"}
            onSelect={handlers.select}
            onOpen={handlers.open}
            onToggleThread={handlers.toggle}
          />
        );
      }}
    />
  );
}
// ANCHOR_END: message_rows
