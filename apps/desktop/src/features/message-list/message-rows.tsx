// design-ref: inbox-list, row-selected | inbox-list__default__light__01 and reader-split__selected__light__01 (rows on --background, no lines between rows, inset 12 from the pane edge); message-row.tsx
import { useMemo, useRef, type KeyboardEvent } from "react";

import type { MessageRow as MessageRowData, ViewRow } from "@/shared/core-client";

import { MessageRow } from "./row/message-row";
import { rowContent } from "./row/row-props.logic";
import { activeList, type ListActions } from "./selection/active-list";
import { useSelection } from "./selection/use-selection";

export interface MessageRowsProps {
  rows: readonly ViewRow[];
  selectedId: number | null;
  onSelect: (message: MessageRowData) => void;
  onOpen?: MessageOpener | undefined;
  /** Whether this list's tab is the visible one: only it answers the list commands. */
  active?: boolean | undefined;
  now: number;
}

/** Opens a message in a tab, in the background or not. */
export type MessageOpener = (message: MessageRowData, options: { background: boolean }) => void;

/** A stable React key for any row. */
export function rowKey(row: ViewRow): string {
  if (row.kind === "Message") return `m${String(row.id)}`;
  if (row.kind === "Thread") return `t${String(row.thread_id)}`;
  return `g${row.key}`;
}

// ANCHOR: message_rows
/** The rows, with single selection; Up and Down move it, and focus follows. */
export function MessageRows({
  rows,
  selectedId,
  onSelect,
  onOpen,
  active = false,
  now,
}: MessageRowsProps) {
  const listRef = useRef<HTMLDivElement>(null);
  const selection = useSelection(rows, selectedId, onSelect);
  const actions = useMemo<ListActions>(() => {
    const reveal = (id: number | null) => {
      if (id === null) return;
      listRef.current
        ?.querySelector(`[data-message-id="${String(id)}"]`)
        ?.scrollIntoView({ block: "nearest" });
    };
    const selected = rows.map(rowContent).find((item) => item?.message.id === selectedId);
    return {
      next: () => {
        reveal(selection.next());
      },
      previous: () => {
        reveal(selection.previous());
      },
      nextUnread: () => {
        reveal(selection.nextUnread());
      },
      previousUnread: () => {
        reveal(selection.previousUnread());
      },
      openSelected: (background) => {
        if (selected) onOpen?.(selected.message, { background });
      },
    };
  }, [rows, selectedId, selection, onOpen]);
  activeList.useProvide(actions, active);
  const anySelected = rows.some((row) => rowContent(row)?.message.id === selectedId);
  const onKeyDown = (event: KeyboardEvent) => {
    const move = { ArrowDown: selection.next, ArrowUp: selection.previous }[event.key];
    if (!move) return;
    event.preventDefault();
    const id = move();
    if (id !== null)
      listRef.current?.querySelector<HTMLElement>(`[data-message-id="${String(id)}"]`)?.focus();
  };
  return (
    <div
      ref={listRef}
      role="listbox"
      aria-label="Messages"
      data-shortcut-context="list"
      tabIndex={-1}
      onKeyDown={onKeyDown}
      className="flex h-full flex-col overflow-y-auto px-3 py-2"
    >
      {rows.map((row, index) => {
        const content = rowContent(row);
        if (!content) return null;
        const selected = content.message.id === selectedId;
        return (
          <MessageRow
            key={rowKey(row)}
            {...content}
            selected={selected}
            focusable={anySelected ? selected : index === 0}
            now={now}
            onSelect={() => {
              onSelect(content.message);
            }}
            onOpen={(background) => {
              onOpen?.(content.message, { background });
            }}
          />
        );
      })}
    </div>
  );
}
// ANCHOR_END: message_rows
