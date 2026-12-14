import { useMemo } from "react";

import type { MessageRow, ViewRow } from "@/shared/core-client";

import { rowContent, type RowContent } from "../row/row-props.logic";
import {
  selectNext,
  selectNextUnread,
  selectPrevious,
  selectPreviousUnread,
  type SelectableRow,
} from "./selection.logic";

type Move = (rows: readonly SelectableRow[], currentId: number | null) => number | null;

/**
 * Selection over the rows on screen. The selected message lives in the mail
 * tab's state; this only works out where each move lands. Each move returns
 * the newly selected id, or null when it stays put.
 */
export function useSelection(
  rows: readonly ViewRow[],
  selectedId: number | null,
  select: (message: MessageRow) => void,
) {
  const items = useMemo(
    () => rows.map(rowContent).filter((item): item is RowContent => item !== null),
    [rows],
  );
  return useMemo(() => {
    const selectable = items.map((item) => ({ id: item.message.id, unread: item.unread }));
    const go = (move: Move) => () => {
      const id = move(selectable, selectedId);
      const item = items.find((candidate) => candidate.message.id === id);
      if (item) select(item.message);
      return item ? id : null;
    };
    return {
      next: go(selectNext),
      previous: go(selectPrevious),
      nextUnread: go(selectNextUnread),
      previousUnread: go(selectPreviousUnread),
    };
  }, [items, selectedId, select]);
}
