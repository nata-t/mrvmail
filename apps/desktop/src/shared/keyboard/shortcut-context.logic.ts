import type { ShortcutContext } from "./shortcut.types";

const CONTEXTS: ReadonlySet<string> = new Set<ShortcutContext>([
  "global",
  "mail",
  "message",
  "list",
  "tree",
]);

export function isShortcutContext(value: string | null | undefined): value is ShortcutContext {
  return value !== null && value !== undefined && CONTEXTS.has(value);
}

/**
 * The contexts a key press happens in: the active tab's, plus the region
 * around the focused element, marked with `data-shortcut-context`.
 */
export function contextsFor(
  tabContext: ShortcutContext | null,
  target: EventTarget | null,
): ShortcutContext[] {
  const region =
    target instanceof Element
      ? target.closest("[data-shortcut-context]")?.getAttribute("data-shortcut-context")
      : null;
  return [tabContext, isShortcutContext(region) ? region : null].filter(
    (context): context is ShortcutContext => context !== null,
  );
}

/** Text fields: plain keys type there instead of running shortcuts. */
export function isEditable(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return target.isContentEditable || target instanceof HTMLTextAreaElement || isTextInput(target);
}

function isTextInput(target: HTMLElement): boolean {
  const nonText = ["checkbox", "radio", "button", "submit", "reset", "range", "color", "file"];
  return target instanceof HTMLInputElement && !nonText.includes(target.type);
}
