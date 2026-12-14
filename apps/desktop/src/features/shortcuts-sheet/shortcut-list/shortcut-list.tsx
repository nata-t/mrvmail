// design-ref: keyboard-shortcuts-sheet, command-palette | missing-reference: no capture of a shortcut sheet; U14 fig:SMhKvO:2:21723 (Guides: grouped help lists) laid out with the palette's parts: muted 12px group headings, 14px titles, faint kbd-hint keys on the right
import { Fragment } from "react";

import { KbdHint } from "@/shared/design-system";
import {
  commandRegistry,
  hintShortcut,
  shortcutRegistry,
  type CommandRegistry,
  type ShortcutRegistry,
} from "@/shared/keyboard";

export interface ShortcutListProps {
  commands?: CommandRegistry;
  shortcuts?: ShortcutRegistry;
}

/** The commands that have keys, by group: "Close tab — Ctrl W or Ctrl F4". */
function groupedShortcuts(commands: CommandRegistry, shortcuts: ShortcutRegistry) {
  const groups = new Map<string, { id: string; title: string; keys: string[] }[]>();
  for (const command of commands.all()) {
    const keys = shortcuts.bindings
      .filter((binding) => binding.commandId === command.id)
      .map((binding) => hintShortcut(binding.combo));
    if (keys.length === 0) continue;
    groups.set(command.group, [
      ...(groups.get(command.group) ?? []),
      { id: command.id, title: command.title, keys },
    ]);
  }
  return [...groups.entries()];
}

// ANCHOR: shortcut_list
/** Every command with its keys, grouped; read by the sheet and the Shortcuts settings page. */
export function ShortcutList({
  commands = commandRegistry,
  shortcuts = shortcutRegistry,
}: ShortcutListProps) {
  return (
    <div className="grid grid-cols-1 gap-x-8 gap-y-6 sm:grid-cols-2">
      {groupedShortcuts(commands, shortcuts).map(([group, items]) => (
        <section key={group} aria-label={group} className="flex flex-col gap-1">
          <h3 className="px-2 pb-1 text-xs font-label-strong text-text-secondary">{group}</h3>
          <dl className="flex flex-col">
            {items.map((item) => (
              <div
                key={item.id}
                className="flex min-h-(--menu-item-height) items-center gap-3 px-2 text-sm"
              >
                <dt className="min-w-0 flex-1 truncate text-text-primary">{item.title}</dt>
                <dd className="flex shrink-0 items-center gap-1.5">
                  {item.keys.map((keys, i) => (
                    <Fragment key={keys}>
                      {i > 0 && <span className="text-xs text-text-faint">or</span>}
                      <KbdHint shortcut={keys} />
                    </Fragment>
                  ))}
                </dd>
              </div>
            ))}
          </dl>
        </section>
      ))}
    </div>
  );
}
// ANCHOR_END: shortcut_list
