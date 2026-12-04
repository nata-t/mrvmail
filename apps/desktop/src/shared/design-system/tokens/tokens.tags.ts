/** The tag hues (tags.css), in palette order. Sender avatars hash into this list. */
export const tagHues = [
  "gray",
  "brown",
  "orange",
  "yellow",
  "green",
  "blue",
  "pink",
  "red",
] as const;

export type TagHue = (typeof tagHues)[number];

/** Every tag token: a fill and a text color per hue. */
export const tagTokens = tagHues.flatMap((hue) => [`--tag-${hue}`, `--tag-${hue}-text`]);
