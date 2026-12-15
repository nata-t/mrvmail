// design-ref: inbox-list | inbox-list__default__light__01 (rows on --background, no lines between rows, inset 12 from the pane edge); only the visible rows are in the DOM, each --row-height tall
import type { Virtualizer } from "@tanstack/react-virtual";
import type { KeyboardEvent, ReactNode, RefObject } from "react";

export interface VirtualRowsProps {
  virtualizer: Virtualizer<HTMLDivElement, Element>;
  /** The scrolling element; `useVirtualRows` measures it. */
  scrollRef: RefObject<HTMLDivElement | null>;
  /** Draws row `index`; called only for rows near the viewport. */
  renderRow: (index: number) => ReactNode;
  label: string;
  onKeyDown?: ((event: KeyboardEvent) => void) | undefined;
}

// ANCHOR: virtual_rows
/** A scrolling list that keeps only the visible rows (and an overscan) in the DOM. */
export function VirtualRows({
  virtualizer,
  scrollRef,
  renderRow,
  label,
  onKeyDown,
}: VirtualRowsProps) {
  const items = virtualizer.getVirtualItems();
  return (
    <div
      ref={scrollRef}
      role="listbox"
      aria-label={label}
      data-virtual-list=""
      data-shortcut-context="list"
      tabIndex={-1}
      onKeyDown={onKeyDown}
      className="h-full overflow-y-auto px-3 py-2 contain-strict"
    >
      <div className="relative w-full" style={{ height: virtualizer.getTotalSize() }}>
        {/* One element moves per frame: the rows inside flow one after another. */}
        <div
          className="absolute inset-x-0 top-0"
          style={{ transform: `translateY(${String(items[0]?.start ?? 0)}px)` }}
        >
          {items.map((item) => (
            <div key={item.key} data-index={item.index} className="h-(--row-height) contain-strict">
              {renderRow(item.index)}
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
// ANCHOR_END: virtual_rows
