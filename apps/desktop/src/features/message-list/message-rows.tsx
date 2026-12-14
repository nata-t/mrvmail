// design-ref: inbox-list, row-selected | inbox-list__default__light__01 and reader-split__selected__light__01 (rows on --background, no lines between rows, inset 12 from the pane edge); message-row.tsx
import { useRef, type KeyboardEvent } from "react";

import type { MessageRow as MessageRowData, ViewRow } from "@/shared/core-client";

import { MessageRow } from "./row/message-row";
import { rowContent } from "./row/row-props.logic";
import { useSelection } from "./selection/use-selection";

export interface MessageRowsProps {
  rows: readonly ViewRow[];
  selectedId: number | null;
  onSelect: (message: MessageRowData) => void;
  onOpen?: MessageOpener | undefined;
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
export function MessageRows({ rows, selectedId, onSelect, onOpen, now }: MessageRowsProps) {
  const listRef = useRef<HTMLDivElement>(null);
  const selection = useSelection(rows, selectedId, onSelect);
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
