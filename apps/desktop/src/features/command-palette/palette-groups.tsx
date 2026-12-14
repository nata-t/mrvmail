// design-ref: command-palette | command-palette__open__dark__01 (a group: muted heading, then icon + label items); command.tsx; U1 Notion Icons
import { useFolderTree } from "@/features/folder-tree";
import { openSettings, SETTINGS_PAGES } from "@/features/settings";
import { tabRegistry, useTabsStore } from "@/features/tabs";
import { mailTabType } from "@/features/three-pane";
import { CommandGroup, CommandItem, Icon } from "@/shared/design-system";

import { goToFolder } from "./go-to-folder.logic";
import { folderItems } from "./palette-items.logic";

/** Runs an action after the palette has closed. */
export type Choose = (action: () => void) => void;

/** "Go to folder": shows the folder in the active, or first, mail tab. */
export function FolderGroup({ choose }: { choose: Choose }) {
  const folders = useFolderTree();
  return (
    <CommandGroup heading="Go to folder">
      {folderItems(folders.data ?? []).map(({ folder, label }) => (
        <CommandItem
          key={folder.id}
          value={`folder ${label}`}
          onSelect={() => {
            choose(() => {
              goToFolder(useTabsStore.getState(), mailTabType.type, folder);
            });
          }}
        >
          <Icon name="folder" size="sm" />
          {label}
        </CommandItem>
      ))}
    </CommandGroup>
  );
}

/** The settings pages: opens settings on one. */
export function SettingsGroup({ choose }: { choose: Choose }) {
  return (
    <CommandGroup heading="Settings">
      {SETTINGS_PAGES.map((page) => (
        <CommandItem
          key={page.id}
          value={`settings ${page.title}`}
          onSelect={() => {
            choose(() => {
              openSettings(page.id);
            });
          }}
        >
          <Icon name={page.icon} size="sm" />
          {page.title}
        </CommandItem>
      ))}
    </CommandGroup>
  );
}

/** The open tabs: switches to one. */
export function TabsGroup({ choose }: { choose: Choose }) {
  const { tabs, switchTo } = useTabsStore();
  return (
    <CommandGroup heading="Open tabs">
      {tabs.map((tab) => {
        const def = tabRegistry.get(tab.type);
        const title = def?.title(tab.state) ?? tab.type;
        return (
          <CommandItem
            key={tab.id}
            value={`tab ${tab.id} ${title}`}
            onSelect={() => {
              choose(() => {
                switchTo(tab.id);
              });
            }}
          >
            <Icon name={def?.icon ?? "file"} size="sm" />
            {title}
          </CommandItem>
        );
      })}
    </CommandGroup>
  );
}
