// design-ref: search-bar, quick-filters | U10 (Contact Sales form fields); dev tool (missing-reference)
import { useState } from "react";

import { referencesFor, surfacesOf } from "./overlay.logic";
import type { OverlayState } from "./use-overlay";

const field =
  "h-7 rounded-sm border border-border-strong bg-surface-base px-2 text-xs text-text-primary";

/** Pick a catalogued reference (filtered by surface) or any local image. */
export function ReferencePicker({ overlay }: { overlay: OverlayState }) {
  const [surface, setSurface] = useState("");
  const refs = surface ? referencesFor(overlay.manifest, surface) : overlay.manifest;
  const chosen = overlay.image?.key.startsWith("local:") ? "" : (overlay.image?.key ?? "");
  return (
    <>
      <select
        aria-label="Surface"
        className={field}
        value={surface}
        onChange={(e) => {
          setSurface(e.target.value);
        }}
      >
        <option value="">All surfaces</option>
        {surfacesOf(overlay.manifest).map((s) => (
          <option key={s} value={s}>
            {s}
          </option>
        ))}
      </select>
      <select
        aria-label="Reference"
        className={field}
        value={chosen}
        onChange={(e) => {
          overlay.chooseReference(e.target.value);
        }}
      >
        <option value="">Choose a reference…</option>
        {refs.map((r) => (
          <option key={r.file} value={r.file}>
            {r.file.replace("screenshots/", "")}
          </option>
        ))}
      </select>
      <label className="flex items-center gap-1">
        or a file
        <input
          type="file"
          accept="image/*"
          aria-label="Reference file"
          className="w-40 text-xs"
          onChange={(e) => {
            const file = e.target.files?.[0];
            if (file) overlay.chooseLocalFile(file);
          }}
        />
      </label>
    </>
  );
}
