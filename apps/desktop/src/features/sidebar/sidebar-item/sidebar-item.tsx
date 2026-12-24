// design-ref: sidebar-item | sidebar-item__default__light__01, sidebar-item__hover-row__light__01; U4 fig:Ml8zBe:1:132 Left sidebar (row 30 tall, padding-x 16, 20px icon 12 from a 14px / 542 --text-secondary label, radius 4, hover --surface-hover); sidebar__default__light__01 footer rows (Settings, Help & support, Trash); U1 Notion Icons
import type { ReactNode } from "react";

import { cn, Icon, type IconName } from "@/shared/design-system";

export interface SidebarItemProps {
  icon: IconName;
  label: string;
  /** Shown on hover, such as an account's address under its name. */
  title?: string;
  /** Makes the row a button; without it the row only shows. */
  onClick?: () => void;
  /** A mark at the end of the row, such as an account's "needs sign-in" warning. */
  trailing?: ReactNode;
}

const rowClasses =
  "flex h-(--sidebar-row-height) w-full items-center gap-3 rounded-sm px-4 text-start text-sm font-label tracking-label text-text-secondary select-none";

// ANCHOR: sidebar_item
/** One plain sidebar row: an icon and a label, as the reference's footer rows. */
export function SidebarItem({ icon, label, title, onClick, trailing }: SidebarItemProps) {
  const content = (
    <>
      <Icon name={icon} size="md" />
      <span className="min-w-0 flex-1 truncate">{label}</span>
      {trailing}
    </>
  );
  if (!onClick) {
    return (
      <div className={rowClasses} title={title}>
        {content}
      </div>
    );
  }
  return (
    <button
      type="button"
      title={title}
      onClick={onClick}
      className={cn(
        rowClasses,
        "cursor-default outline-none hover:bg-surface-hover focus-visible:ring-2 focus-visible:ring-focus-ring",
      )}
    >
      {content}
    </button>
  );
}
// ANCHOR_END: sidebar_item
