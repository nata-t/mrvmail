// design-ref: sidebar | sidebar__default__light__01; U4 fig:Ml8zBe:1:132 Left sidebar (padding 8 at the sides and 16 top and bottom, groups 24 apart, on --sidebar)
import type { ReactNode } from "react";

import { SidebarSection } from "./sidebar-section/sidebar-section";
import { useCollapsedSections } from "./use-collapsed-sections";

export interface SidebarSectionData {
  /** Stable id, saved when the section is collapsed: `account:<id>`. */
  id: string;
  title: string;
  content: ReactNode;
}

// ANCHOR: sidebar
/** The sidebar: one collapsible section per account, top to bottom. */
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
          onToggle={() => {
            toggle(section.id);
          }}
        >
          {section.content}
        </SidebarSection>
      ))}
    </nav>
  );
}
// ANCHOR_END: sidebar
