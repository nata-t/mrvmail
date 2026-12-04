// design-ref: search-results, quick-filters | U14 (Guides category lists), U15 (Careers grouped lists)
import { useState } from "react";

import { LibraryCard } from "./library-card";
import { entriesFor, groupByKind, librarySurfaces } from "./library.logic";
import { useLibrary } from "./use-library";

export interface LibraryBrowserProps {
  onOpen: (key: string, url: string) => void;
}

// ANCHOR: library_browser
/** Every library.json entry, grouped by kind and filterable by surface. */
export function LibraryBrowser({ onOpen }: LibraryBrowserProps) {
  const { entries, loaded } = useLibrary();
  const [surface, setSurface] = useState("");
  const shown = entriesFor(entries, surface);
  if (!loaded) return <p className="text-sm text-text-muted">Loading the library…</p>;
  return (
    <div className="flex flex-col gap-6">
      <div className="flex items-center gap-3 text-sm text-text-muted">
        <select
          aria-label="Filter by surface"
          className="h-7 rounded-sm border border-border-strong bg-surface-base px-2 text-xs text-text-primary"
          value={surface}
          onChange={(e) => {
            setSurface(e.target.value);
          }}
        >
          <option value="">All surfaces</option>
          {librarySurfaces(entries).map((s) => (
            <option key={s} value={s}>
              {s}
            </option>
          ))}
        </select>
        <output aria-label="Entry count">
          {shown.length} of {entries.length} entries
        </output>
      </div>
      {groupByKind(shown).map(([kind, group]) => (
        <section key={kind} aria-label={kind} className="flex flex-col gap-3">
          <h2 className="text-xs font-label-strong text-text-muted">
            {kind} ({group.length})
          </h2>
          <ul className="flex flex-wrap gap-4">
            {group.map((entry) => (
              <LibraryCard key={entry.id} entry={entry} onOpen={onOpen} />
            ))}
          </ul>
        </section>
      ))}
    </div>
  );
}
// ANCHOR_END: library_browser
