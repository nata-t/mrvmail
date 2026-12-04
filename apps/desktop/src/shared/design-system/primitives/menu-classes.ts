/**
 * Classes shared by dropdown menus, context menus and select menus, measured
 * on dropdown-menu__open__dark__01 (scale ≈ 1.36): a raised panel inset 6,
 * items 36 tall with a 16px icon 12 from the label, 12px group labels on rows
 * 26 tall, and a hover fill with the small radius.
 */

// ANCHOR: menu_classes
export const menuPanelClasses =
  "z-(--z-popover) min-w-56 overflow-x-hidden overflow-y-auto rounded-md bg-popover p-1.5 text-popover-foreground shadow-popover outline-none data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=closed]:animate-out data-[state=closed]:fade-out-0";

export const menuItemClasses =
  "relative flex h-(--menu-item-height) w-full cursor-default items-center gap-3 rounded-sm px-2 text-sm text-text-primary outline-none select-none data-disabled:pointer-events-none data-disabled:opacity-50 data-highlighted:bg-surface-hover data-[state=open]:bg-surface-hover data-[variant=danger]:text-danger [&_svg]:shrink-0 [&_svg]:text-text-muted data-[variant=danger]:[&_svg]:text-danger";

/** Checkbox and radio items keep room on the left for their indicator. */
export const menuCheckItemClasses = "pl-9";
export const menuIndicatorClasses =
  "absolute left-2 flex size-(--icon-sm) items-center justify-center";

export const menuLabelClasses = "px-2 py-1 text-xs font-label-strong text-text-muted";

export const menuSeparatorClasses = "-mx-1.5 my-1 h-px bg-border-subtle";

export const menuShortcutClasses = "ml-auto pl-4 text-xs text-text-faint";
// ANCHOR_END: menu_classes
