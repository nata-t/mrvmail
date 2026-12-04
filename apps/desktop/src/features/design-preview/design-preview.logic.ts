// Pure helpers for the Design Preview (Phase 2.6.1). No React.
import type { IconName } from "@/shared/design-system";

export const PREVIEW_VIEW = "design-preview";

export interface PreviewSection {
  id: string;
  label: string;
  icon: IconName;
  /** The step that fills the section in. */
  step: string;
}

// ANCHOR: sections
export const previewSections: readonly PreviewSection[] = [
  { id: "colors", label: "Colors", icon: "eye", step: "2.6.2" },
  { id: "type", label: "Type", icon: "file", step: "2.6.2" },
  { id: "space", label: "Space", icon: "list", step: "2.6.2" },
  { id: "radius-shadow", label: "Radius & Shadow", icon: "views", step: "2.6.2" },
  { id: "motion", label: "Motion", icon: "refresh", step: "2.6.2" },
  { id: "icons", label: "Icons", icon: "star", step: "2.6.4a" },
  { id: "illustrations", label: "Illustrations", icon: "home", step: "2.6.4a" },
  { id: "primitives", label: "Primitives", icon: "settings", step: "2.6.3" },
  { id: "mail-blocks", label: "Mail blocks", icon: "mail", step: "2.6.3" },
  { id: "library", label: "Library", icon: "folder", step: "2.6.4a" },
];
// ANCHOR_END: sections

/** True when the URL asks for the preview: ?view=design-preview. */
export function wantsDesignPreview(search: string): boolean {
  return new URLSearchParams(search).get("view") === PREVIEW_VIEW;
}

/** The section named in the URL hash (#icons), or the first one. */
export function sectionFromHash(hash: string): PreviewSection {
  const id = hash.replace(/^#/, "");
  return previewSections.find((s) => s.id === id) ?? (previewSections[0] as PreviewSection);
}
