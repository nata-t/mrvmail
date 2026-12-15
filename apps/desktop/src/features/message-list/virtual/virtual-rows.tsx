// design-ref: inbox-list | inbox-list__default__light__01 (rows on --background, no lines between rows, inset 12 from the pane edge); only the visible rows are in the DOM, each --row-height tall
import { useRef, type ReactNode } from "react";

import { useVirtualRows } from "./use-virtual-rows";

export interface VirtualRowsProps {
  count: number;
  /** Draws row `index`; called only for rows near the viewport. */
  renderRow: (index: number) => ReactNode;
  label: string;
}

// ANCHOR: virtual_rows
/** A scrolling list that keeps only the visible rows (and an overscan) in the DOM. */
export function VirtualRows({ count, renderRow, label }: VirtualRowsProps) {
  const scrollRef = useRef<HTMLDivElement>(null);
  const virtualizer = useVirtualRows(count, scrollRef);
  return (
    <div
      ref={scrollRef}
      role="listbox"
      aria-label={label}
      data-virtual-list=""
      className="h-full overflow-y-auto px-3 py-2 contain-strict"
    >
      <div className="relative w-full" style={{ height: virtualizer.getTotalSize() }}>
        {virtualizer.getVirtualItems().map((item) => (
          <div
            key={item.key}
            data-index={item.index}
            className="absolute inset-x-0 top-0 h-(--row-height) contain-strict"
            style={{ transform: `translateY(${String(item.start)}px)` }}
          >
            {renderRow(item.index)}
          </div>
        ))}
      </div>
    </div>
  );
}
// ANCHOR_END: virtual_rows
