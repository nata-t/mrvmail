import { useMemo } from "react";

import type { MessageRow, ViewRow } from "@/shared/core-client";

import type { MessageOpener } from "../message-rows";
import type { IndexedRow } from "../use-message-window";
import { rowContent } from "../row/row-props.logic";
import type { ListActions } from "./active-list";
import { useSelection } from "./use-selection";

/** Each loaded message's position in the view, for scrolling to it. */
export function positionsOf(loaded: readonly IndexedRow[]): Map<number, number> {
  return new Map(
    loaded.flatMap(({ index, row }) => {
      const content = rowContent(row);
      return content ? [[content.message.id, index] as const] : [];
    }),
  );
}

export interface ListActionInputs {
  loaded: readonly IndexedRow[];
  selectedId: number | null;
  onSelect: (message: MessageRow) => void;
  onOpen?: MessageOpener | undefined;
  onSetAllThreads?: ((expanded: boolean) => void) | undefined;
}

// ANCHOR: use_list_actions
/**
 * Selection moves over the loaded rows (the visible pages and the buffer
 * page), then `reveal` scrolls the new row into view by its position.
 */
export function useListActions(
  { loaded, selectedId, onSelect, onOpen, onSetAllThreads }: ListActionInputs,
  reveal: (index: number) => void,
) {
  const rows = useMemo<ViewRow[]>(() => loaded.map((entry) => entry.row), [loaded]);
  const positions = useMemo(() => positionsOf(loaded), [loaded]);
  const selection = useSelection(rows, selectedId, onSelect);
  return useMemo(() => {
    const show = (id: number | null) => {
      const index = id === null ? undefined : positions.get(id);
      if (index !== undefined) reveal(index);
      return id;
    };
    const selected = rows.map(rowContent).find((item) => item?.message.id === selectedId);
    const actions: ListActions = {
      next: () => void show(selection.next()),
      previous: () => void show(selection.previous()),
      nextUnread: () => void show(selection.nextUnread()),
      previousUnread: () => void show(selection.previousUnread()),
      openSelected: (background, conversation = false) => {
        if (selected) onOpen?.(selected.message, { background, conversation });
      },
      openSelectedInWindow: () => {
        if (selected) onOpen?.(selected.message, { background: false, window: true });
      },
      setAllThreadsExpanded: (expanded) => {
        onSetAllThreads?.(expanded);
      },
    };
    return { actions, selection, positions, anySelected: selected !== undefined };
  }, [rows, positions, selection, selectedId, onOpen, onSetAllThreads, reveal]);
}
// ANCHOR_END: use_list_actions
