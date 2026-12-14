// design-ref: sidebar-item | sidebar-item__default__light__01, sidebar-item__hover-row__light__01, sidebar-item__selected__light__01; U4 fig:Ml8zBe:1:132 Left sidebar (row 30 tall, padding-x 16, 20px icon 12 from a 14px / 542 --text-secondary label, radius 4, selected --surface-selected-nav, hover --surface-hover); U4 page-tree caret on hover for folders with subfolders; U1 Notion Icons; count-badge
import type { CSSProperties, KeyboardEvent, MouseEvent } from "react";

import type { FolderNode } from "@/shared/core-client";
import { cn, CountBadge, Icon } from "@/shared/design-system";

import { folderIcon } from "./folder-row.logic";

export interface FolderRowProps {
  node: FolderNode;
  depth: number;
  hasChildren: boolean;
  expanded: boolean;
  selected: boolean;
  /** The one row of the tree that takes Tab focus (roving tabindex, 3.3.3). */
  focusable: boolean;
  onSelect: () => void;
  onToggle: () => void;
  onKeyDown?: ((event: KeyboardEvent<HTMLDivElement>) => void) | undefined;
}

// ANCHOR: folder_row
/** One folder: icon, name and unread count. Subfolders indent by 12px a level. */
export function FolderRow(props: FolderRowProps) {
  const { node, depth, hasChildren, expanded, selected, focusable, onSelect, onKeyDown } = props;
  return (
    <div
      role="treeitem"
      aria-level={depth + 1}
      aria-selected={selected}
      aria-expanded={hasChildren ? expanded : undefined}
      tabIndex={focusable ? 0 : -1}
      data-folder-id={node.id}
      onClick={onSelect}
      onKeyDown={onKeyDown}
      style={indent(depth)}
      className={cn(
        "group flex h-(--sidebar-row-height) cursor-default items-center gap-3 rounded-sm ps-(--row-indent) pe-2 text-sm font-label tracking-label text-text-secondary outline-none select-none hover:bg-surface-hover focus-visible:ring-2 focus-visible:ring-focus-ring",
        selected && "bg-surface-selected-nav text-text-primary hover:bg-surface-selected-nav",
      )}
    >
      <FolderIcon {...props} />
      <span className="min-w-0 flex-1 truncate">{node.name}</span>
      <CountBadge count={node.unread_count} noun="unread" />
    </div>
  );
}
// ANCHOR_END: folder_row

/** Row padding: 16 at the top level, plus 12 (the icon gap) for each level down. */
function indent(depth: number): CSSProperties {
  return {
    "--row-indent": `calc(var(--space-4) + ${String(depth)} * var(--space-3))`,
  } as CSSProperties;
}

/** The folder's icon; for a folder with subfolders it turns into the caret on hover. */
function FolderIcon({ node, hasChildren, expanded, onToggle }: FolderRowProps) {
  const icon = <Icon name={folderIcon(node.flags)} size="md" />;
  if (!hasChildren) {
    return <span className="flex size-5 shrink-0 items-center justify-center">{icon}</span>;
  }
  const toggle = (event: MouseEvent) => {
    event.stopPropagation();
    onToggle();
  };
  return (
    <span className="relative flex size-5 shrink-0 items-center justify-center">
      <span className="group-hover:invisible">{icon}</span>
      <button
        type="button"
        tabIndex={-1}
        aria-label={expanded ? `Collapse ${node.name}` : `Expand ${node.name}`}
        onClick={toggle}
        className="invisible absolute inset-0 flex items-center justify-center rounded-sm text-text-muted group-hover:visible hover:bg-surface-selected-nav"
      >
        <Icon name={expanded ? "chevron-down" : "chevron-right"} size="sm" />
      </button>
    </span>
  );
}
