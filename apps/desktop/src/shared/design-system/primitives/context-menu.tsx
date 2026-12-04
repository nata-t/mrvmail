// design-ref: context-menu, row-hover-actions | no context-menu capture (missing-reference): same panel and items as dropdown-menu__open__dark__01
import * as React from "react";
import { ContextMenu as Menu } from "radix-ui";

import { cn } from "../cn";
import { Icon } from "../icons/icon";
import {
  menuCheckItemClasses,
  menuIndicatorClasses,
  menuItemClasses,
  menuLabelClasses,
  menuPanelClasses,
  menuSeparatorClasses,
  menuShortcutClasses,
} from "./menu-classes";

type ItemVariant = { variant?: "default" | "danger" };

const ContextMenu = Menu.Root;
const ContextMenuTrigger = Menu.Trigger;
const ContextMenuGroup = Menu.Group;
const ContextMenuRadioGroup = Menu.RadioGroup;
const ContextMenuSub = Menu.Sub;

function ContextMenuContent({ className, ...props }: React.ComponentProps<typeof Menu.Content>) {
  return (
    <Menu.Portal>
      <Menu.Content
        data-slot="context-menu-content"
        className={cn(
          menuPanelClasses,
          "max-h-(--radix-context-menu-content-available-height)",
          className,
        )}
        {...props}
      />
    </Menu.Portal>
  );
}

function ContextMenuItem({
  className,
  variant = "default",
  ...props
}: React.ComponentProps<typeof Menu.Item> & ItemVariant) {
  return (
    <Menu.Item
      data-slot="context-menu-item"
      data-variant={variant}
      className={cn(menuItemClasses, className)}
      {...props}
    />
  );
}

function ContextMenuCheckboxItem({
  className,
  children,
  ...props
}: React.ComponentProps<typeof Menu.CheckboxItem>) {
  return (
    <Menu.CheckboxItem
      data-slot="context-menu-checkbox-item"
      className={cn(menuItemClasses, menuCheckItemClasses, className)}
      {...props}
    >
      <span className={menuIndicatorClasses}>
        <Menu.ItemIndicator>
          <Icon name="check" size="sm" />
        </Menu.ItemIndicator>
      </span>
      {children}
    </Menu.CheckboxItem>
  );
}

function ContextMenuRadioItem({
  className,
  children,
  ...props
}: React.ComponentProps<typeof Menu.RadioItem>) {
  return (
    <Menu.RadioItem
      data-slot="context-menu-radio-item"
      className={cn(menuItemClasses, menuCheckItemClasses, className)}
      {...props}
    >
      <span className={menuIndicatorClasses}>
        <Menu.ItemIndicator>
          <span className="block size-1.5 rounded-full bg-text-primary" />
        </Menu.ItemIndicator>
      </span>
      {children}
    </Menu.RadioItem>
  );
}

function ContextMenuLabel({ className, ...props }: React.ComponentProps<typeof Menu.Label>) {
  return (
    <Menu.Label
      data-slot="context-menu-label"
      className={cn(menuLabelClasses, className)}
      {...props}
    />
  );
}

function ContextMenuSeparator({
  className,
  ...props
}: React.ComponentProps<typeof Menu.Separator>) {
  return (
    <Menu.Separator
      data-slot="context-menu-separator"
      className={cn(menuSeparatorClasses, className)}
      {...props}
    />
  );
}

/** The key hint at the end of an item, in the faint color (command-palette). */
function ContextMenuShortcut({ className, ...props }: React.ComponentProps<"span">) {
  return (
    <span
      data-slot="context-menu-shortcut"
      className={cn(menuShortcutClasses, className)}
      {...props}
    />
  );
}

function ContextMenuSubTrigger({
  className,
  children,
  ...props
}: React.ComponentProps<typeof Menu.SubTrigger>) {
  return (
    <Menu.SubTrigger
      data-slot="context-menu-sub-trigger"
      className={cn(menuItemClasses, className)}
      {...props}
    >
      {children}
      <Icon name="chevron-right" size="sm" className="ml-auto" />
    </Menu.SubTrigger>
  );
}

function ContextMenuSubContent({
  className,
  ...props
}: React.ComponentProps<typeof Menu.SubContent>) {
  return (
    <Menu.Portal>
      <Menu.SubContent
        data-slot="context-menu-sub-content"
        className={cn(menuPanelClasses, className)}
        {...props}
      />
    </Menu.Portal>
  );
}

export {
  ContextMenu,
  ContextMenuCheckboxItem,
  ContextMenuContent,
  ContextMenuGroup,
  ContextMenuItem,
  ContextMenuLabel,
  ContextMenuRadioGroup,
  ContextMenuRadioItem,
  ContextMenuSeparator,
  ContextMenuShortcut,
  ContextMenuSub,
  ContextMenuSubContent,
  ContextMenuSubTrigger,
  ContextMenuTrigger,
};
