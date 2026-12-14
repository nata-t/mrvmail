// design-ref: command-palette | command-palette__open__dark__01 (groups with muted headings, icon + label + faint shortcut items, footer hints), command.tsx and palette-demo.tsx (2.4.4); kbd-hint; U1 Notion Icons per group
import { useTabsStore } from "@/features/tabs";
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
import { FolderGroup, SettingsGroup, TabsGroup, type Choose } from "./palette-groups";
import { byGroup, groupIcon } from "./palette-items.logic";

function activeContext(): CommandContext {
  const { tabs, activeId } = useTabsStore.getState();
  const type = tabs.find((tab) => tab.id === activeId)?.type;
  return { contexts: isShortcutContext(type) ? [type] : [] };
}

// ANCHOR: command_palette
/**
 * Ctrl+K. Every enabled command with its keys, every folder, every settings
 * page and every open tab. Choosing closes the palette first, so focus is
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
  const choose: Choose = (action) => {
    setOpen(false);
    action();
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
        {byGroup(commands).map(([group, items]) => (
          <CommandGroup key={group} heading={group}>
            {items.map((command) => (
              <CommandRow
                key={command.id}
                command={command}
                onChoose={() => {
                  choose(() => {
                    commandRegistry.run(command.id, context);
                  });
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

function CommandRow({ command, onChoose }: { command: Command; onChoose: () => void }) {
  const combo = shortcutRegistry.comboFor(command.id);
  return (
    <CommandItem
      value={`${command.title} ${command.group}`}
      keywords={[...(command.keywords ?? [])]}
      onSelect={onChoose}
    >
      <Icon name={groupIcon(command.group)} size="sm" />
      {command.title}
      {combo && <KbdHint shortcut={hintShortcut(combo)} className="ms-auto" />}
    </CommandItem>
  );
}
