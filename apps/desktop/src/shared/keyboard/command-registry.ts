import type { ShortcutContext } from "./shortcut.types";

/** What a command sees when it runs: which contexts are active. */
export interface CommandContext {
  contexts: readonly ShortcutContext[];
}

// ANCHOR: command
/** Something the user can do from a key, the palette or a menu. */
export interface Command {
  /** Dotted id, such as `tabs.close`. */
  id: string;
  title: string;
  /** Heading it is listed under in the palette and the shortcut sheet. */
  group: string;
  run: (context: CommandContext) => void;
  /** Disabled commands are left out of the palette and ignored by keys. */
  isEnabled?: (context: CommandContext) => boolean;
  /** More words the palette finds it by ("dark" for the theme toggle). */
  keywords?: readonly string[];
  /** False for key-only commands, such as "Go to tab 3". */
  inPalette?: boolean;
}
// ANCHOR_END: command

export interface CommandRegistry {
  /** Adds a command; a second one with the same id is ignored. */
  register: (command: Command) => void;
  get: (id: string) => Command | undefined;
  all: () => Command[];
  /** Runs a command if it exists and is enabled; says whether it ran. */
  run: (id: string, context: CommandContext) => boolean;
}

export function createCommandRegistry(): CommandRegistry {
  const commands = new Map<string, Command>();
  return {
    register: (command) => {
      if (!commands.has(command.id)) commands.set(command.id, command);
    },
    get: (id) => commands.get(id),
    all: () => [...commands.values()],
    run: (id, context) => {
      const command = commands.get(id);
      if (!command || command.isEnabled?.(context) === false) return false;
      command.run(context);
      return true;
    },
  };
}

/** The app's commands; each feature registers its own (3.6.4). */
export const commandRegistry = createCommandRegistry();

export function registerCommand(command: Command): void {
  commandRegistry.register(command);
}
