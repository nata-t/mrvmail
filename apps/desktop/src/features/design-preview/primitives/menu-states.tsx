// design-ref: dropdown-menu, context-menu, command-palette | dropdown-menu__open__dark__01 (raised panel, 36px items, hover fill), command-palette__open__dark__01 (selected item)
import {
  Command,
  CommandGroup,
  CommandItem,
  CommandList,
  CommandShortcut,
  cn,
  Icon,
  menuItemClasses,
  menuLabelClasses,
  menuPanelClasses,
  menuSeparatorClasses,
  menuShortcutClasses,
} from "@/shared/design-system";

/**
 * A menu panel held open, built from the classes every dropdown, context and
 * select menu shares, with each item state forced through its data attribute.
 */
function MenuPanelStates() {
  return (
    <div role="group" aria-label="Menu item states" className={cn(menuPanelClasses, "w-60")}>
      <div className={menuLabelClasses}>States</div>
      <div className={menuItemClasses}>
        <Icon name="reply" size="sm" /> default <span className={menuShortcutClasses}>R</span>
      </div>
      <div className={menuItemClasses} data-highlighted="">
        <Icon name="forward" size="sm" /> hover <span className={menuShortcutClasses}>F</span>
      </div>
      <div className={menuItemClasses} data-state="open">
        <Icon name="folder" size="sm" /> submenu open
      </div>
      <div className={menuItemClasses} data-disabled="">
        <Icon name="archive" size="sm" /> disabled
      </div>
      <div className={menuSeparatorClasses} />
      <div className={menuItemClasses} data-variant="danger">
        <Icon name="trash" size="sm" /> danger
      </div>
      <div className={menuItemClasses} data-variant="danger" data-highlighted="">
        <Icon name="trash" size="sm" /> danger hover
      </div>
    </div>
  );
}

/** The palette list inline: the first item is selected, as when it opens. */
function PaletteStates() {
  return (
    <Command
      aria-label="Palette item states"
      className={cn(menuPanelClasses, "h-auto w-72")}
      shouldFilter={false}
    >
      <CommandList>
        <CommandGroup heading="States">
          <CommandItem>
            <Icon name="compose" size="sm" /> selected <CommandShortcut>C</CommandShortcut>
          </CommandItem>
          <CommandItem>
            <Icon name="inbox" size="sm" /> default <CommandShortcut>G then I</CommandShortcut>
          </CommandItem>
          <CommandItem disabled>
            <Icon name="drafts" size="sm" /> disabled
          </CommandItem>
        </CommandGroup>
      </CommandList>
    </Command>
  );
}

export function MenuStates() {
  return (
    <div className="flex flex-wrap items-start gap-6">
      <MenuPanelStates />
      <PaletteStates />
    </div>
  );
}
