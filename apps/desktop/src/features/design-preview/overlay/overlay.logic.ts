// Pure helpers for the reference overlay (Phase 2.6.4). No React.

export type OverlayMode = "side-by-side" | "onion" | "difference";
export const overlayModes: readonly OverlayMode[] = ["side-by-side", "onion", "difference"];
export const zoomLevels = [1, 2, 4] as const;
export type Zoom = (typeof zoomLevels)[number];

export interface Offset {
  x: number;
  y: number;
}

/** One entry of design/references/manifest.json (tools/design-refs/build-manifest.mjs). */
export interface ReferenceEntry {
  surface: string;
  state: string;
  theme: "light" | "dark";
  file: string;
  figma?: string;
  also?: string[];
}

/** Where the dev server serves design/references/ (vite.serve-references.ts). */
export const REFS_URL = "/__refs/";

export const referenceUrl = (file: string) => `${REFS_URL}${file}`;

/** Every surface that has a reference, directly or through `also`, sorted. */
export function surfacesOf(entries: readonly ReferenceEntry[]): string[] {
  const all = entries.flatMap((e) => [e.surface, ...(e.also ?? [])]);
  return [...new Set(all)].sort();
}

/** References showing a surface: its own captures first, then larger ones. */
export function referencesFor(entries: readonly ReferenceEntry[], surface: string) {
  const own = entries.filter((e) => e.surface === surface);
  const shared = entries.filter((e) => e.surface !== surface && e.also?.includes(surface));
  return [...own, ...shared];
}

// ANCHOR: nudge
const STEPS: Record<string, Offset> = {
  ArrowLeft: { x: -1, y: 0 },
  ArrowRight: { x: 1, y: 0 },
  ArrowUp: { x: 0, y: -1 },
  ArrowDown: { x: 0, y: 1 },
};

/** Moves the reference 1px per arrow key (10px with Shift); null for other keys. */
export function nudge(offset: Offset, key: string, shift: boolean): Offset | null {
  const step = STEPS[key];
  if (!step) return null;
  const size = shift ? 10 : 1;
  return { x: offset.x + step.x * size, y: offset.y + step.y * size };
}
// ANCHOR_END: nudge

const offsetKey = (file: string) => `mrv.overlay.offset:${file}`;

/** The saved offset for a reference; storage may be missing or blocked. */
export function loadOffset(storage: Storage | undefined, file: string): Offset {
  try {
    const raw = storage?.getItem(offsetKey(file));
    const parsed: unknown = raw ? JSON.parse(raw) : null;
    if (isOffset(parsed)) return parsed;
  } catch {
    // Blocked storage or bad JSON: start from the origin.
  }
  return { x: 0, y: 0 };
}

export function saveOffset(storage: Storage | undefined, file: string, offset: Offset) {
  try {
    storage?.setItem(offsetKey(file), JSON.stringify(offset));
  } catch {
    // Saving is a convenience; a blocked storage just forgets the offset.
  }
}

function isOffset(value: unknown): value is Offset {
  if (typeof value !== "object" || value === null) return false;
  const { x, y } = value as Record<string, unknown>;
  return typeof x === "number" && typeof y === "number";
}
