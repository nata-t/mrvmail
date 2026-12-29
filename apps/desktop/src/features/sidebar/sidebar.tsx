// design-ref: sidebar, sync-status | sidebar__default__light__01 (footer rows at the bottom, the sync row last); U4 fig:Ml8zBe:1:132 Left sidebar (padding 8 at the sides and 16 top and bottom, groups 24 apart, on --sidebar)
import type { ReactNode } from "react";

import { SyncStatus } from "@/features/sync-status";

import { AccountsSection } from "./accounts-section/accounts-section";
import { SidebarSection } from "./sidebar-section/sidebar-section";
import { useCollapsedSections } from "./use-collapsed-sections";

export interface SidebarSectionData {
  /** Stable id, saved when the section is collapsed: `account:<id>`. */
  id: string;
  title: string;
  /** Header controls, such as the account menu. */
  actions?: ReactNode;
  content: ReactNode;
}

/** The id the accounts section is saved under when collapsed. */
const ACCOUNTS_SECTION = "accounts";

// ANCHOR: sidebar
/**
 * The sidebar: one collapsible section per account, top to bottom, then the
 * accounts and "Add account" at the bottom.
 */
export function Sidebar({ sections }: { sections: SidebarSectionData[] }) {
  const { isCollapsed, toggle, isLoading } = useCollapsedSections();
  if (isLoading) {
    return null;
  }
  return (
    <nav aria-label="Folders" className="flex h-full flex-col gap-6 overflow-y-auto px-2 py-4">
      {sections.map((section) => (
        <SidebarSection
          key={section.id}
          title={section.title}
          collapsed={isCollapsed(section.id)}
          actions={section.actions}
          onToggle={() => {
            toggle(section.id);
          }}
        >
          {section.content}
        </SidebarSection>
      ))}
      <AccountsSection
        collapsed={isCollapsed(ACCOUNTS_SECTION)}
        onToggle={() => {
          toggle(ACCOUNTS_SECTION);
        }}
      />
      <SyncStatus />
    </nav>
  );
}
// ANCHOR_END: sidebar
