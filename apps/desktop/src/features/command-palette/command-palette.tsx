// design-ref: command-palette | command-palette__open__dark__01 (a "Recent" group first, then groups with muted headings, icon + label + faint shortcut items, footer hints), command.tsx and palette-demo.tsx (2.4.4); kbd-hint; U1 Notion Icons per group
import { z } from "zod";

import { useTabsStore } from "@/features/tabs";
import { useSetting } from "@/shared/core-client";
import {
  CommandDialog,
  CommandEmpty,
  CommandFooter,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  Icon,
  KbdHint,
} from "@/shared/design-system";
import {
  commandRegistry,
  hintShortcut,
  isShortcutContext,
  shortcutRegistry,
  type Command,
  type CommandContext,
} from "@/shared/keyboard";

import { usePaletteStore } from "./command-palette.store";
import { pushRecent, RECENT_COMMANDS, recentCommands } from "./recent-commands.logic";
import { FolderGroup, SettingsGroup, TabsGroup, type Choose } from "./palette-groups";
import { byGroup, groupIcon } from "./palette-items.logic";

const recentSchema = z.array(z.string()).max(20);

function activeContext(): CommandContext {
  const { tabs, activeId } = useTabsStore.getState();
  const type = tabs.find((tab) => tab.id === activeId)?.type;
  return { contexts: isShortcutContext(type) ? [type] : [] };
}

// ANCHOR: command_palette
/**
 * Ctrl+K. The commands last run from it on top, then every enabled command
 * with its keys, every folder, every settings page and every open tab. Choosing closes the palette first, so focus is
 * back where it was when the command runs.
 */
export function CommandPalette() {
  const { open, setOpen, returnFocusTo } = usePaletteStore();
  const context = activeContext();
  const commands = commandRegistry
    .all()
    .filter(
      (command) =>
        command.id !== "palette.open" &&
        command.inPalette !== false &&
        command.isEnabled?.(context) !== false,
    );
  const [recent, setRecent] = useSetting(RECENT_COMMANDS, recentSchema, []);
  const choose: Choose = (action) => {
    setOpen(false);
    action();
  };
  const run = (command: Command) => {
    choose(() => {
      setRecent(pushRecent(recent, command.id));
      commandRegistry.run(command.id, context);
    });
  };
  return (
    <CommandDialog
      open={open}
      onOpenChange={setOpen}
      onCloseAutoFocus={(event) => {
        event.preventDefault();
        if (returnFocusTo?.isConnected) returnFocusTo.focus();
      }}
    >
      <CommandInput placeholder="Search commands, folders and tabs…" />
      <CommandList>
        <CommandEmpty>Nothing matches.</CommandEmpty>
        <RecentGroup commands={recentCommands(recent, commands)} onRun={run} />
        {byGroup(commands).map(([group, items]) => (
          <CommandGroup key={group} heading={group}>
            {items.map((command) => (
              <CommandRow
                key={command.id}
                command={command}
                onChoose={() => {
                  run(command);
                }}
              />
            ))}
          </CommandGroup>
        ))}
        <FolderGroup choose={choose} />
        <SettingsGroup choose={choose} />
        <TabsGroup choose={choose} />
      </CommandList>
      <CommandFooter>
        <span>↑↓ Select</span>
        <span>↵ Run</span>
      </CommandFooter>
    </CommandDialog>
  );
}
// ANCHOR_END: command_palette

/** The commands last run from the palette, on top, newest first. */
function RecentGroup({
  commands,
  onRun,
}: {
  commands: Command[];
  onRun: (command: Command) => void;
}) {
  if (commands.length === 0) return null;
  return (
    <CommandGroup heading="Recent">
      {commands.map((command) => (
        <CommandRow
          key={command.id}
          command={command}
          value={`recent ${command.title} ${command.group}`}
          onChoose={() => {
            onRun(command);
          }}
        />
      ))}
    </CommandGroup>
  );
}

function CommandRow({
  command,
  value = `${command.title} ${command.group}`,
  onChoose,
}: {
  command: Command;
  value?: string;
  onChoose: () => void;
}) {
  const combo = shortcutRegistry.comboFor(command.id);
  return (
    <CommandItem value={value} keywords={[...(command.keywords ?? [])]} onSelect={onChoose}>
      <Icon name={groupIcon(command.group)} size="sm" />
      {command.title}
      {combo && <KbdHint shortcut={hintShortcut(combo)} className="ms-auto" />}
    </CommandItem>
  );
}
