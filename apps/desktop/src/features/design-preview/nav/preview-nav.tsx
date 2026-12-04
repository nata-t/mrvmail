// design-ref: sidebar, sidebar-item, sidebar-section | U4 (Page 1 sidebar, fig:Ml8zBe:1:850; figma-values.md § Left sidebar)
import { cn, Icon } from "@/shared/design-system";

import type { PreviewSection } from "../design-preview.logic";

export interface PreviewNavProps {
  sections: readonly PreviewSection[];
  current: string;
  onSelect: (id: string) => void;
}

// ANCHOR: nav
export function PreviewNav({ sections, current, onSelect }: PreviewNavProps) {
  return (
    <nav
      aria-label="Design Preview sections"
      className="flex w-(--sidebar-width) shrink-0 flex-col gap-6 overflow-y-auto border-r border-border-subtle bg-surface-sunken px-2 py-4"
    >
      <p className="px-4 text-xs font-label-strong text-text-muted">Design Preview</p>
      <ul className="flex flex-col gap-1">
        {sections.map((section) => {
          const selected = section.id === current;
          return (
            <li key={section.id}>
              <a
                href={`#${section.id}`}
                aria-current={selected ? "page" : undefined}
                onClick={() => {
                  onSelect(section.id);
                }}
                className={cn(
                  "flex h-(--sidebar-row-height) items-center gap-3 rounded-sm px-4 text-sm font-label tracking-label text-text-secondary outline-none transition-colors hover:bg-surface-hover focus-visible:ring-2 focus-visible:ring-focus-ring",
                  selected &&
                    "bg-surface-selected-nav text-text-primary hover:bg-surface-selected-nav",
                )}
              >
                <Icon name={section.icon} size="md" />
                {section.label}
              </a>
            </li>
          );
        })}
      </ul>
    </nav>
  );
}
// ANCHOR_END: nav
