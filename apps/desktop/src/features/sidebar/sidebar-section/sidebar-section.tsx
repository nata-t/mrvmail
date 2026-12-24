// design-ref: sidebar-section | sidebar-section__default__light__01, sidebar__default__light__01 ("Favourites ⌄" open, "Team ›" closed); U4 fig:Ml8zBe:1:132 Left sidebar (header 12px / 568 --text-muted, padding-x 16, 16px chevron 4 after the label, rows 8 below); hover fill derived from sidebar-item
import { useId, type ReactNode } from "react";

import { Icon } from "@/shared/design-system";

export interface SidebarSectionProps {
  title: string;
  collapsed: boolean;
  onToggle: () => void;
  /** Controls at the header's end, such as an account's "···" menu. */
  actions?: ReactNode;
  children: ReactNode;
}

/** One collapsible group in the sidebar, such as an account's folders. */
export function SidebarSection({
  title,
  collapsed,
  onToggle,
  actions,
  children,
}: SidebarSectionProps) {
  const contentId = useId();
  return (
    <section aria-label={title} className="group/section flex flex-col gap-2">
      <div className="flex items-center gap-1 pe-2">
        <button
          type="button"
          aria-expanded={!collapsed}
          aria-controls={contentId}
          onClick={onToggle}
          title={title}
          className="flex w-fit max-w-full min-w-0 items-center gap-1 rounded-sm px-4 text-xs font-label-strong text-text-muted outline-none hover:bg-surface-hover focus-visible:ring-2 focus-visible:ring-focus-ring"
        >
          {/* A long account address ends in "…" so the chevron always shows. */}
          <span className="min-w-0 truncate">{title}</span>
          <Icon name={collapsed ? "chevron-right" : "chevron-down"} size="sm" />
        </button>
        {actions && (
          <div className="ms-auto opacity-0 group-focus-within/section:opacity-100 group-hover/section:opacity-100">
            {actions}
          </div>
        )}
      </div>
      <div id={contentId} hidden={collapsed}>
        {children}
      </div>
    </section>
  );
}
