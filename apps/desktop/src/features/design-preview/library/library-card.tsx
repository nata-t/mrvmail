// design-ref: snippets-picker, search-results | U16 (Personal Use template gallery cards), U14 (Guides result cards)
import { useState } from "react";

import { Icon } from "@/shared/design-system";

import { thumbnailUrl, type LibraryEntry } from "./library.logic";

export interface LibraryCardProps {
  entry: LibraryEntry;
  onOpen: (key: string, url: string) => void;
}

/** One library entry: its picture (if any), label, kind, usage rows and surfaces. */
export function LibraryCard({ entry, onOpen }: LibraryCardProps) {
  const [missing, setMissing] = useState(false);
  const url = thumbnailUrl(entry);
  return (
    <li className="flex w-60 flex-col overflow-hidden rounded-sm border border-border-subtle bg-surface-base">
      <button
        type="button"
        disabled={missing}
        aria-label={`Open ${entry.label} in the overlay`}
        onClick={() => {
          onOpen(entry.id, url);
        }}
        className="flex h-36 items-center justify-center bg-surface-sunken outline-none focus-visible:ring-2 focus-visible:ring-focus-ring disabled:cursor-default"
      >
        {missing ? (
          <span className="flex flex-col items-center gap-1 text-xs text-text-faint">
            <Icon name="eye" size="lg" />
            No cached picture
          </span>
        ) : (
          <img
            src={url}
            alt=""
            loading="lazy"
            className="max-h-full max-w-full object-contain"
            onError={() => {
              setMissing(true);
            }}
          />
        )}
      </button>
      <div className="flex flex-col gap-1 p-3 text-xs">
        <p className="truncate text-sm font-label text-text-primary" title={entry.label}>
          {entry.label}
        </p>
        <p className="text-text-muted">
          {entry.kind}
          {entry.usage_rows.length > 0 && ` · ${entry.usage_rows.join(", ")}`}
        </p>
        <p className="line-clamp-2 text-text-faint" title={entry.surfaces.join(", ")}>
          {entry.surfaces.join(", ")}
        </p>
      </div>
    </li>
  );
}
