// App moments → Club illustrations (Phase 2.2.7a; usage rows U2 and U3).
// People and ideas come from Notion Club, work and productivity from Office
// Club, delivery and payments from Ecommerce Club. Files are in
// svg/<set>/<name>.<style>.svg, written by tools/design-refs/export-illustrations.mjs.

export type IllustrationSet = "notion-club" | "office-club" | "ecommerce-club";

export interface IllustrationSource {
  set: IllustrationSet;
  name: string;
  /** Why this drawing fits the moment. */
  why: string;
}

// ANCHOR: illustration_uses
export const illustrationUses = {
  "inbox-zero": { set: "office-club", name: "on-the-laptop", why: "calm, floating with a laptop" },
  "no-search-results": {
    set: "notion-club",
    name: "research-panel",
    why: "a magnifier still looking",
  },
  offline: { set: "notion-club", name: "no-answer", why: "a shrug: nothing reaches us" },
  "sync-error": { set: "office-club", name: "puzzle", why: "pieces that don't fit" },
  "send-success": {
    set: "notion-club",
    name: "design-proposal",
    why: "a paper plane hits its target",
  },
  scheduled: { set: "office-club", name: "time-flies", why: "a clock with wings" },
  "first-run": { set: "office-club", name: "growing", why: "climbing the first steps" },
  "no-contacts": { set: "office-club", name: "handshake", why: "people meeting" },
  "empty-calendar": { set: "office-club", name: "taking-note", why: "a blank page to plan on" },
  "ai-thinking": { set: "office-club", name: "thinking", why: "someone thinking it through" },
  "no-message-selected": {
    set: "notion-club",
    name: "reviewing",
    why: "someone reading, waiting for something to read",
  },
  importing: {
    set: "office-club",
    name: "project-development",
    why: "hands assembling the pieces: work under way",
  },
  "browser-sign-in": {
    set: "office-club",
    name: "on-the-laptop",
    why: "someone at a laptop: the sign-in goes on in the browser",
  },
  "outbox-empty": {
    set: "ecommerce-club",
    name: "air-delivery",
    why: "everything is on its way (U3)",
  },
} as const satisfies Record<string, IllustrationSource>;
// ANCHOR_END: illustration_uses

export type IllustrationMoment = keyof typeof illustrationUses;
export type IllustrationStyle = "regular" | "duotone";
