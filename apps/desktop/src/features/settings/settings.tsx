// design-ref: settings-modal, empty-state | missing-reference: no capture of a settings screen; built from U4 fig:Ml8zBe:1:132 (page list styled as sidebar-item rows on --sidebar: 30 tall, 20px icon 12 from a 14px / 542 label, selected --surface-selected-nav) and U5 fig:Ml8zBe:1:174 (document column --document-width, top padding 80, title text-2xl bold); empty-state (first-run, U2) for pages filled later
import type { ReactNode } from "react";

import { cn, EmptyState, Icon } from "@/shared/design-system";

import { SETTINGS_PAGES, settingsPage, type SettingsPageId } from "./settings-pages";

export interface SettingsViewProps {
  pageId: SettingsPageId;
  onPageChange: (pageId: SettingsPageId) => void;
  /** Pages that have content; the rest say which phase fills them. */
  pages?: Partial<Record<SettingsPageId, ReactNode>>;
}

// ANCHOR: settings_view
/** Settings: the page list on the left, the chosen page as a document on the right. */
export function SettingsView({ pageId, onPageChange, pages = {} }: SettingsViewProps) {
  const page = settingsPage(pageId);
  return (
    <div className="flex h-full">
      <nav
        aria-label="Settings pages"
        className="flex w-(--sidebar-width) shrink-0 flex-col gap-0.5 border-e border-border-subtle bg-sidebar px-2 py-4"
      >
        {SETTINGS_PAGES.map((entry) => (
          <button
            key={entry.id}
            type="button"
            aria-current={entry.id === pageId ? "page" : undefined}
            onClick={() => {
              onPageChange(entry.id);
            }}
            className={cn(
              "flex h-(--sidebar-row-height) items-center gap-3 rounded-sm px-4 text-start text-sm font-label tracking-label text-text-secondary outline-none hover:bg-surface-hover focus-visible:ring-2 focus-visible:ring-focus-ring",
              entry.id === pageId &&
                "bg-surface-selected-nav text-text-primary hover:bg-surface-selected-nav",
            )}
          >
            <Icon name={entry.icon} size="md" />
            {entry.title}
          </button>
        ))}
      </nav>
      <main className="min-w-0 flex-1 overflow-y-auto">
        <article
          aria-labelledby="settings-page-title"
          className="mx-auto flex w-full max-w-(--document-width) flex-col gap-6 px-6 pt-20 pb-10"
        >
          <h1 id="settings-page-title" className="text-2xl font-bold text-text-primary">
            {page.title}
          </h1>
          {pages[pageId] ?? (
            <EmptyState
              moment="first-run"
              title={`${page.title} settings come in Phase ${String(page.phase)}`}
              body="Nothing to set here yet."
            />
          )}
        </article>
      </main>
    </div>
  );
}
// ANCHOR_END: settings_view
