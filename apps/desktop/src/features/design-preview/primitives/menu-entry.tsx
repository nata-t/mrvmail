// design-ref: dropdown-menu, context-menu, command-palette | dropdown-menu__open__dark__01, command-palette__open__dark__01
import { useState } from "react";

import {
  Button,
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuShortcut,
  ContextMenuTrigger,
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
  Icon,
} from "@/shared/design-system";

import { MenuStates } from "./menu-states";
import { PaletteDemo } from "./palette-demo";
import { PreviewEntry, PreviewRow } from "./preview-grid";

function DropdownDemo() {
  const [snippets, setSnippets] = useState(true);
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="secondary">Open menu</Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent>
        <DropdownMenuLabel>Message</DropdownMenuLabel>
        <DropdownMenuItem>
          <Icon name="reply" size="sm" /> Reply <DropdownMenuShortcut>R</DropdownMenuShortcut>
        </DropdownMenuItem>
        <DropdownMenuItem>
          <Icon name="forward" size="sm" /> Forward <DropdownMenuShortcut>F</DropdownMenuShortcut>
        </DropdownMenuItem>
        <DropdownMenuItem>
          <Icon name="archive" size="sm" /> Archive <DropdownMenuShortcut>E</DropdownMenuShortcut>
        </DropdownMenuItem>
        <DropdownMenuSub>
          <DropdownMenuSubTrigger>
            <Icon name="folder" size="sm" /> Move to
          </DropdownMenuSubTrigger>
          <DropdownMenuSubContent>
            <DropdownMenuItem>Receipts</DropdownMenuItem>
            <DropdownMenuItem>Travel</DropdownMenuItem>
          </DropdownMenuSubContent>
        </DropdownMenuSub>
        <DropdownMenuSeparator />
        <DropdownMenuLabel>View</DropdownMenuLabel>
        <DropdownMenuCheckboxItem checked={snippets} onCheckedChange={setSnippets}>
          Show snippets
        </DropdownMenuCheckboxItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem variant="danger">
          <Icon name="trash" size="sm" /> Delete <DropdownMenuShortcut>#</DropdownMenuShortcut>
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function ContextDemo() {
  return (
    <ContextMenu>
      <ContextMenuTrigger className="flex h-10 w-64 items-center rounded-sm border border-dashed border-border-subtle px-3 text-sm text-text-muted">
        Right-click here
      </ContextMenuTrigger>
      <ContextMenuContent>
        <ContextMenuItem>
          <Icon name="mail" size="sm" /> Mark as unread <ContextMenuShortcut>U</ContextMenuShortcut>
        </ContextMenuItem>
        <ContextMenuItem>
          <Icon name="star" size="sm" /> Star <ContextMenuShortcut>S</ContextMenuShortcut>
        </ContextMenuItem>
        <ContextMenuSeparator />
        <ContextMenuItem variant="danger">
          <Icon name="trash" size="sm" /> Delete
        </ContextMenuItem>
      </ContextMenuContent>
    </ContextMenu>
  );
}

export function MenuEntry() {
  return (
    <PreviewEntry title="Menus and command palette">
      <PreviewRow label="dropdown">
        <DropdownDemo />
      </PreviewRow>
      <PreviewRow label="context">
        <ContextDemo />
      </PreviewRow>
      <PreviewRow label="palette">
        <PaletteDemo />
      </PreviewRow>
      <PreviewRow label="states">
        <MenuStates />
      </PreviewRow>
    </PreviewEntry>
  );
}
