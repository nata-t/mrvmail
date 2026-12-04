// Pure helpers for the library browser (Phase 2.6.4a). No React.
import { REFS_URL } from "../overlay/overlay.logic";

/** One entry of design/references/library.json (design.py build). */
export interface LibraryEntry {
  id: string;
  source: "figma" | "screenshot";
  label: string;
  kind: string;
  description: string;
  surfaces: string[];
  usage_rows: string[];
  url?: string;
  path?: string;
}

// Figma frames already exported in Phase 2.1 and 2.2: their exports serve as
// thumbnails without spending Figma calls. Others use an optional cache file
// (design/references/cache/<id>.png, gitignored).
const EXPORTED: Record<string, string> = {
  "fig:Ml8zBe:1:174": "screenshots/app-frame__notion-page-2__light__01.png",
  "fig:b8rhGY:14363:11": "figma-export/notion-icons-components.svg",
  "fig:b8rhGY:14363:9": "figma-export/notion-club-components.svg",
  "fig:b8rhGY:14363:8": "figma-export/office-club-components.svg",
  "fig:b8rhGY:14363:10": "figma-export/ecommerce-club-components.svg",
};

/** Where to load an entry's picture from (dev server, /__refs/). */
export function thumbnailUrl(entry: LibraryEntry): string {
  if (entry.source === "screenshot" && entry.path) {
    return REFS_URL + entry.path.replace(/^design\/references\//, "");
  }
  const exported = EXPORTED[entry.id];
  if (exported) return REFS_URL + exported;
  return `${REFS_URL}cache/${entry.id.replaceAll(":", "_")}.png`;
}

// ANCHOR: by_surface
/**
 * Entries that serve a surface: through a usage row or a screenshot named after
 * it, plus the entries for every surface (U1 icons). Pack previews (contact
 * sheets of the paid packs, no usable vectors) are left out. Same rule as
 * `design.py refs`.
 */
export function entriesFor(entries: readonly LibraryEntry[], surface: string): LibraryEntry[] {
  if (!surface) return [...entries];
  return entries.filter(
    (e) => e.kind !== "pack-preview" && (e.surfaces.includes(surface) || e.surfaces.includes("*")),
  );
}
// ANCHOR_END: by_surface

/** Entries grouped by kind, kinds in a fixed reading order. */
export function groupByKind(entries: readonly LibraryEntry[]): [string, LibraryEntry[]][] {
  const order = [
    "surface-capture",
    "app-screen",
    "website-page",
    "icon-set",
    "illustration-set",
    "wallpaper",
    "pack-preview",
    "cover",
  ];
  const kinds = [...new Set(entries.map((e) => e.kind))].sort(
    (a, b) => (order.indexOf(a) + 1 || 99) - (order.indexOf(b) + 1 || 99),
  );
  return kinds.map((kind) => [kind, entries.filter((e) => e.kind === kind)]);
}

/** Every surface any entry serves, sorted, without the "*" wildcard. */
export function librarySurfaces(entries: readonly LibraryEntry[]): string[] {
  return [...new Set(entries.flatMap((e) => e.surfaces))].filter((s) => s !== "*").sort();
}
