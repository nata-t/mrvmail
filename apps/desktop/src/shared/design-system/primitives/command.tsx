// design-ref: command-palette | command-palette__open__dark__01 (scale ≈ 1.71: panel ≈ 740 wide, input row 48 with a 16px search icon and 16px text, groups with 12px headings, 36px items with icon, label and faint shortcut, footer row 34)
import * as React from "react";
import { Command as CommandPrimitive } from "cmdk";

import { cn } from "../cn";
import { Icon } from "../icons/icon";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "./dialog";
import { menuShortcutClasses } from "./menu-classes";

function Command({ className, ...props }: React.ComponentProps<typeof CommandPrimitive>) {
  return (
    <CommandPrimitive
      data-slot="command"
      className={cn(
        "flex w-full flex-col overflow-hidden bg-surface-raised text-text-primary",
        className,
      )}
      {...props}
    />
  );
}

// ANCHOR: command_dialog
/**
 * The palette: a dialog near the top of the window, without a close button.
 * Opened by a key rather than a trigger, it says where focus goes on close
 * through `onCloseAutoFocus`.
 */
function CommandDialog({
  title = "Command palette",
  description = "Search for a command to run",
  onCloseAutoFocus,
  children,
  ...props
}: React.ComponentProps<typeof Dialog> & {
  title?: string;
  description?: string;
  onCloseAutoFocus?: React.ComponentProps<typeof DialogContent>["onCloseAutoFocus"];
}) {
  return (
    <Dialog {...props}>
      <DialogContent
        showClose={false}
        onCloseAutoFocus={onCloseAutoFocus}
        className="top-14 max-w-(--command-palette-width) translate-y-0 gap-0 overflow-hidden p-0"
      >
        <DialogTitle className="sr-only">{title}</DialogTitle>
        <DialogDescription className="sr-only">{description}</DialogDescription>
        <Command>{children}</Command>
      </DialogContent>
    </Dialog>
  );
}
// ANCHOR_END: command_dialog

function CommandInput({
  className,
  ...props
}: React.ComponentProps<typeof CommandPrimitive.Input>) {
  return (
    <div
      data-slot="command-input-wrapper"
      className="flex h-12 items-center gap-2.5 border-b border-border-subtle px-4 text-text-muted"
    >
      <Icon name="search" size="sm" />
      <CommandPrimitive.Input
        data-slot="command-input"
        className={cn(
          "h-full w-full bg-transparent text-base text-text-primary outline-none placeholder:text-text-placeholder disabled:opacity-50",
          className,
        )}
        {...props}
      />
    </div>
  );
}

function CommandList({ className, ...props }: React.ComponentProps<typeof CommandPrimitive.List>) {
  return (
    <CommandPrimitive.List
      data-slot="command-list"
      className={cn(
        "max-h-(--command-list-max-height) scroll-py-2 overflow-x-hidden overflow-y-auto p-2 outline-none",
        className,
      )}
      {...props}
    />
  );
}

function CommandEmpty({
  className,
  ...props
}: React.ComponentProps<typeof CommandPrimitive.Empty>) {
  return (
    <CommandPrimitive.Empty
      data-slot="command-empty"
      className={cn("py-6 text-center text-sm text-text-muted", className)}
      {...props}
    />
  );
}

/** Groups after the first sit 20 lower, as "View" and "Navigation" do. */
function CommandGroup({
  className,
  ...props
}: React.ComponentProps<typeof CommandPrimitive.Group>) {
  return (
    <CommandPrimitive.Group
      data-slot="command-group"
      className={cn(
        "not-first:pt-5 **:[[cmdk-group-heading]]:flex **:[[cmdk-group-heading]]:h-5 **:[[cmdk-group-heading]]:items-center **:[[cmdk-group-heading]]:px-2.5 **:[[cmdk-group-heading]]:text-xs **:[[cmdk-group-heading]]:font-label-strong **:[[cmdk-group-heading]]:text-text-secondary",
        className,
      )}
      {...props}
    />
  );
}

function CommandSeparator({
  className,
  ...props
}: React.ComponentProps<typeof CommandPrimitive.Separator>) {
  return (
    <CommandPrimitive.Separator
      data-slot="command-separator"
      className={cn("-mx-2 my-2 h-px bg-border-subtle", className)}
      {...props}
    />
  );
}

function CommandItem({ className, ...props }: React.ComponentProps<typeof CommandPrimitive.Item>) {
  return (
    <CommandPrimitive.Item
      data-slot="command-item"
      className={cn(
        "relative flex h-(--menu-item-height) cursor-default items-center gap-2 rounded-sm px-2.5 text-sm text-text-primary outline-none select-none data-[disabled=true]:pointer-events-none data-[disabled=true]:opacity-50 data-[selected=true]:bg-surface-hover [&_svg]:shrink-0 [&_svg]:text-text-muted",
        className,
      )}
      {...props}
    />
  );
}

function CommandShortcut({ className, ...props }: React.ComponentProps<"span">) {
  return (
    <span data-slot="command-shortcut" className={cn(menuShortcutClasses, className)} {...props} />
  );
}

/** The key hints row under the list ("Select", "Open"). */
function CommandFooter({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="command-footer"
      className={cn(
        "flex items-center gap-4 border-t border-border-subtle px-4 py-2 text-xs text-text-muted",
        className,
      )}
      {...props}
    />
  );
}

export {
  Command,
  CommandDialog,
  CommandEmpty,
  CommandFooter,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandSeparator,
  CommandShortcut,
};
