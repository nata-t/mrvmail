// design-ref: inbox-row, date-group-header, loading-state | message-row.tsx for a loaded row, date-group-header.tsx for a heading, thread-toggle.tsx on a thread row; list-skeleton's row (MessageSkeletonRow) while its page loads
import { memo } from "react";

import type { MessageRow as MessageRowData, SortColumn, ViewRow } from "@/shared/core-client";
import { MessageSkeletonRow } from "@/shared/design-system";

import { GroupHeader } from "./date-group-header";
import { groupLabel } from "./group-label.logic";
import { MessageRow } from "./message-row";
import { rowContent } from "./row-props.logic";
import { ThreadToggle } from "./thread-toggle";

export interface ListRowProps {
  index: number;
  /** Undefined while the row's page is still loading. */
  row: ViewRow | undefined;
  selected: boolean;
  focusable: boolean;
  now: number;
  /** The view's sort column, which names group headings. */
  sort: SortColumn;
  /** A threaded view: message rows are inside open threads. */
  threaded: boolean;
  /** Stable across renders, so unchanged rows skip rendering. */
  onSelect: (message: MessageRowData) => void;
  onOpen: (message: MessageRowData, background: boolean) => void;
  onToggleThread: (thread: number, expanded: boolean) => void;
}

// ANCHOR: list_row
/**
 * One slot of the virtual list: a message, a thread, a group heading, or a
 * skeleton while its page loads. Memoized: while scrolling, only the rows
 * coming into view render; the rest keep their output.
 */
export const ListRow = memo(function ListRow(props: ListRowProps) {
  const { index, row, selected, focusable, now, onSelect, onOpen } = props;
  if (!row) return <MessageSkeletonRow index={index} />;
  if (row.kind === "GroupHeader") {
    return <GroupHeader label={groupLabel(row.key, props.sort)} count={row.message_count} />;
  }
  const content = rowContent(row);
  if (!content) return null;
  const toggle = row.kind === "Thread" && row.message_count > 1 && (
    <ThreadToggle
      expanded={row.expanded}
      onToggle={() => {
        props.onToggleThread(row.thread_id, !row.expanded);
      }}
    />
  );
  return (
    <MessageRow
      {...content}
      threadToggle={toggle}
      indent={props.threaded && row.kind === "Message"}
      selected={selected}
      focusable={focusable}
      now={now}
      onSelect={() => {
        onSelect(content.message);
      }}
      onOpen={(background) => {
        onOpen(content.message, background);
      }}
    />
  );
});
// ANCHOR_END: list_row
