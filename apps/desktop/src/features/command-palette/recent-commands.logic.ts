import type { Command } from "@/shared/keyboard";

/** `ui.palette.recent`: the commands last run from the palette, newest first. */
export const RECENT_COMMANDS = "ui.palette.recent";

/** How many recent commands the palette keeps and shows. */
export const MAX_RECENT = 5;

// ANCHOR: push_recent
/** `id` moved to the front, without repeats, at most {@link MAX_RECENT}. */
export function pushRecent(recent: readonly string[], id: string): string[] {
  return [id, ...recent.filter((other) => other !== id)].slice(0, MAX_RECENT);
}
// ANCHOR_END: push_recent

/** The recent commands that still exist and can run now, newest first. */
export function recentCommands(
  recent: readonly string[],
  available: readonly Command[],
): Command[] {
  const byId = new Map(available.map((command) => [command.id, command]));
  return recent.flatMap((id) => {
    const command = byId.get(id);
    return command ? [command] : [];
  });
}
