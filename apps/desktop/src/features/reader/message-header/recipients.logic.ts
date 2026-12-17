import type { EmailAddress } from "@/shared/core-client";

/** How many recipients are named before "+N". */
const NAMED = 2;

/** "Ana Lee" → "Ana"; a bare address → its part before the "@". */
export function shortName(address: EmailAddress): string {
  const name = address.name?.trim();
  if (name) return name.split(/\s+/)[0] ?? name;
  return address.address.split("@")[0] ?? address.address;
}

// ANCHOR: summarize_recipients
/**
 * To and Cc in one short line: "To me, Ana +3" (the reader header's "To …"). The user's own addresses
 * read "me"; duplicates count once.
 */
export function summarizeRecipients(
  to: EmailAddress[],
  cc: EmailAddress[],
  mine: string[] = [],
): string {
  const own = new Set(mine.map((a) => a.toLowerCase()));
  const seen = new Set<string>();
  const names: string[] = [];
  for (const address of [...to, ...cc]) {
    const key = address.address.toLowerCase();
    if (seen.has(key)) continue;
    seen.add(key);
    names.push(own.has(key) ? "me" : shortName(address));
  }
  if (names.length === 0) return "";
  const shown = names.slice(0, NAMED).join(", ");
  const more = names.length - NAMED;
  return more > 0 ? `To ${shown} +${String(more)}` : `To ${shown}`;
}
// ANCHOR_END: summarize_recipients
