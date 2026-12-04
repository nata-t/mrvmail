// ANCHOR: format_shortcut
export type Platform = "mac" | "other";

const keyNames: Record<string, { mac: string; other: string; spoken: string }> = {
  mod: { mac: "⌘", other: "Ctrl", spoken: "Control" },
  ctrl: { mac: "⌃", other: "Ctrl", spoken: "Control" },
  shift: { mac: "⇧", other: "Shift", spoken: "Shift" },
  alt: { mac: "⌥", other: "Alt", spoken: "Alt" },
  enter: { mac: "↵", other: "Enter", spoken: "Enter" },
  esc: { mac: "Esc", other: "Esc", spoken: "Escape" },
};

/** The platform from the user agent: ⌘ on macOS, Ctrl elsewhere. */
export function currentPlatform(): Platform {
  return /Mac/i.test(globalThis.navigator.userAgent) ? "mac" : "other";
}

function keyText(key: string, platform: Platform, spoken: boolean): string {
  const named = keyNames[key.toLowerCase()];
  if (named) {
    return spoken ? named.spoken : named[platform];
  }
  return key.length === 1 ? key.toUpperCase() : key;
}

/**
 * Formats a shortcut as the command palette writes it. Keys pressed together
 * are joined with "+" in the input ("mod+a" → "Ctrl A"); keys pressed one
 * after another are separated by spaces ("g t" → "G then T").
 */
export function formatShortcut(shortcut: string, platform: Platform, spoken = false): string {
  return shortcut
    .trim()
    .split(/\s+/)
    .map((combo) =>
      combo
        .split("+")
        .map((key) => keyText(key, platform, spoken))
        .join(" "),
    )
    .join(" then ");
}
// ANCHOR_END: format_shortcut
