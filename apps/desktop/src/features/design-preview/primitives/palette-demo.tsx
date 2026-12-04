// design-ref: command-palette | command-palette__open__dark__01 (groups, icon + label + shortcut items, footer hints)
import { useState } from "react";

import {
  Button,
  CommandDialog,
  CommandEmpty,
  CommandFooter,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandShortcut,
  Icon,
  type IconName,
} from "@/shared/design-system";

type DemoCommand = { icon: IconName; label: string; shortcut?: string };

const groups: { heading: string; commands: DemoCommand[] }[] = [
  {
    heading: "Mail",
    commands: [
      { icon: "compose", label: "Compose", shortcut: "C" },
      { icon: "check", label: "Select all", shortcut: "Ctrl A" },
      { icon: "plus", label: "New snippet" },
    ],
  },
  {
    heading: "Go to",
    commands: [
      { icon: "inbox", label: "Go to Inbox", shortcut: "G then I" },
      { icon: "sent", label: "Go to Sent", shortcut: "G then T" },
      { icon: "drafts", label: "Go to Drafts", shortcut: "G then D" },
    ],
  },
];

/** A palette with demo commands, opened from a button. */
export function PaletteDemo() {
  const [open, setOpen] = useState(false);
  return (
    <>
      <Button
        variant="secondary"
        onClick={() => {
          setOpen(true);
        }}
      >
        Open command palette
      </Button>
      <CommandDialog open={open} onOpenChange={setOpen}>
        <CommandInput placeholder="Search commands…" />
        <CommandList>
          <CommandEmpty>No commands found.</CommandEmpty>
          {groups.map((group) => (
            <CommandGroup key={group.heading} heading={group.heading}>
              {group.commands.map((command) => (
                <CommandItem key={command.label}>
                  <Icon name={command.icon} size="sm" />
                  {command.label}
                  {command.shortcut && <CommandShortcut>{command.shortcut}</CommandShortcut>}
                </CommandItem>
              ))}
            </CommandGroup>
          ))}
        </CommandList>
        <CommandFooter>
          <span>↑↓ Select</span>
          <span>↵ Open</span>
        </CommandFooter>
      </CommandDialog>
    </>
  );
}
