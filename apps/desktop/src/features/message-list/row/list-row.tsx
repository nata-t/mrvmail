// design-ref: inbox-row, loading-state | message-row.tsx for a loaded row; list-skeleton's row (MessageSkeletonRow) while its page loads
import { memo } from "react";

import type { MessageRow as MessageRowData, ViewRow } from "@/shared/core-client";
import { MessageSkeletonRow } from "@/shared/design-system";

import { MessageRow } from "./message-row";
import { rowContent } from "./row-props.logic";

export interface ListRowProps {
  index: number;
  /** Undefined while the row's page is still loading. */
  row: ViewRow | undefined;
  selected: boolean;
  focusable: boolean;
  now: number;
  /** Stable across renders, so unchanged rows skip rendering. */
  onSelect: (message: MessageRowData) => void;
  onOpen: (message: MessageRowData, background: boolean) => void;
}

// ANCHOR: list_row
/**
 * One slot of the virtual list. Memoized: while scrolling, only the rows
 * coming into view render; the rest keep their output.
 */
export const ListRow = memo(function ListRow(props: ListRowProps) {
  const { index, row, selected, focusable, now, onSelect, onOpen } = props;
  if (!row) return <MessageSkeletonRow index={index} />;
  const content = rowContent(row);
  // TODO(phase-4.8.4): draw group headings.
  if (!content) return null;
  return (
    <MessageRow
      {...content}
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
