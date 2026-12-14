// design-ref: tab-bar | missing-reference: no capture shows a tab strip; built from the segmented control (toggle.tsx md: muted label, --surface-hover on hover, --surface-selected-nav when active, radius 4) with a 16px U1 icon, Thunderbird's tab widths (--tab-min-width, --tab-max-width) and an xs close button shown on hover
import { useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import type { KeyboardEvent, MouseEvent } from "react";

import { cn, Icon, IconButton, type IconName } from "@/shared/design-system";

export interface TabItemProps {
  id: string;
  title: string;
  icon: IconName;
  active: boolean;
  closable: boolean;
  onSelect: () => void;
  onClose: () => void;
  /** Left or Right: move focus to the tab beside this one. */
  onFocusSibling: (direction: -1 | 1) => void;
}

// ANCHOR: tab_item
/**
 * One tab. A tab that can't close can't be dragged either (tabmail-tabs.js).
 * Middle-click closes; Space lifts it to reorder with the arrow keys.
 */
export function TabItem(props: TabItemProps) {
  const { id, title, icon, active, closable, onSelect, onClose } = props;
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({
    id,
    disabled: !closable,
  });
  const dragKeys = listeners?.onKeyDown as ((event: KeyboardEvent) => void) | undefined;
  const onKeyDown = keyHandler(props, isDragging, dragKeys);
  return (
    <div
      ref={setNodeRef}
      {...attributes}
      {...listeners}
      id={`tab-${id}`}
      role="tab"
      // dnd-kit marks a tab it may not drag as aria-disabled; it still works as a tab.
      aria-disabled={undefined}
      aria-selected={active}
      aria-controls={`tab-panel-${id}`}
      tabIndex={active ? 0 : -1}
      title={title}
      style={{
        transform: CSS.Translate.toString(transform),
        transition,
      }}
      onClick={onSelect}
      onKeyDown={onKeyDown}
      onMouseDown={(event: MouseEvent) => {
        if (event.button === 1) event.preventDefault(); // no autoscroll on middle-click
      }}
      onAuxClick={(event: MouseEvent) => {
        if (event.button === 1 && closable) onClose();
      }}
      className={cn(
        "group flex h-8 max-w-(--tab-max-width) min-w-(--tab-min-width) shrink-0 cursor-default items-center gap-2 rounded-sm ps-3 pe-1 text-sm font-medium tracking-label text-text-muted outline-none select-none hover:bg-surface-hover hover:text-text-primary focus-visible:ring-2 focus-visible:ring-focus-ring",
        active && "bg-surface-selected-nav text-text-primary hover:bg-surface-selected-nav",
        isDragging && "z-(--z-sticky) shadow-control",
      )}
    >
      <Icon name={icon} size="sm" className="shrink-0" />
      <span className="min-w-0 flex-1 truncate">{title}</span>
      {closable && (
        <IconButton
          icon="close"
          label={`Close ${title}`}
          size="xs"
          tabIndex={-1}
          className={cn("invisible group-hover:visible", active && "visible")}
          onPointerDown={(event) => {
            event.stopPropagation(); // a press on × is not a drag
          }}
          onClick={(event) => {
            event.stopPropagation();
            onClose();
          }}
        />
      )}
    </div>
  );
}
// ANCHOR_END: tab_item

function keyHandler(
  { onSelect, onFocusSibling }: TabItemProps,
  dragging: boolean,
  dragKeys: ((event: KeyboardEvent) => void) | undefined,
) {
  return (event: KeyboardEvent) => {
    if (!dragging && (event.key === "ArrowLeft" || event.key === "ArrowRight")) {
      event.preventDefault();
      onFocusSibling(event.key === "ArrowLeft" ? -1 : 1);
      return;
    }
    if (!dragging && event.key === "Enter") {
      onSelect();
      return;
    }
    dragKeys?.(event);
  };
}
