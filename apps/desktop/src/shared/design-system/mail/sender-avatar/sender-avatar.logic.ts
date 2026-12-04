import { tagHues, type TagHue } from "../../tokens/tokens.tags";

// ANCHOR: hue_for
/**
 * The tag hue for an address. FNV-1a over the normalized address, so the same
 * sender gets the same color everywhere, whatever the case or spacing.
 */
export function hueFor(email: string): TagHue {
  let hash = 0x811c9dc5;
  for (const char of email.trim().toLowerCase()) {
    hash ^= char.codePointAt(0) ?? 0;
    hash = Math.imul(hash, 0x01000193) >>> 0;
  }
  return tagHues[hash % tagHues.length] ?? "gray";
}
// ANCHOR_END: hue_for

/**
 * Up to `count` initials: the first letters of the first and last words of
 * the display name, or the first letter of the address when there is no name.
 */
export function initialsFor(name: string | undefined, email: string, count: 1 | 2 = 2): string {
  const words = (name ?? "").split(/\s+/).filter((word) => /\p{L}|\p{N}/u.test(word));
  const letters =
    words.length > 0
      ? [words[0], words.length > 1 ? words.at(-1) : undefined]
      : [email.trim().replace(/^["'<]+/, "")];
  return letters
    .map((word) => /\p{L}|\p{N}/u.exec(word ?? "")?.[0] ?? "")
    .join("")
    .slice(0, count)
    .toUpperCase();
}
