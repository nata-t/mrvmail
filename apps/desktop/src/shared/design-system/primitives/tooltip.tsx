// design-ref: tooltip, toast | derived from the small dark "download" toasts (inbox-list__snippets__light__01, inbox-list__default__dark__01); no tooltip capture (missing-reference)
import * as React from "react";
import { Tooltip as TooltipPrimitive } from "radix-ui";

import { cn } from "../cn";

/** A tooltip carries its own provider, so it works anywhere without app setup. */
function Tooltip({
  delayDuration = 400,
  ...props
}: React.ComponentProps<typeof TooltipPrimitive.Root>) {
  return (
    <TooltipPrimitive.Provider delayDuration={delayDuration}>
      <TooltipPrimitive.Root data-slot="tooltip" {...props} />
    </TooltipPrimitive.Provider>
  );
}

const TooltipTrigger = TooltipPrimitive.Trigger;

// ANCHOR: tooltip_content
/**
 * Dark in both themes, like the captured toasts: small text on the inverse
 * surface (with the dark theme's 1px edge), and an optional shortcut hint in
 * the faint color after the label.
 */
function TooltipContent({
  className,
  sideOffset = 6,
  shortcut,
  children,
  ...props
}: React.ComponentProps<typeof TooltipPrimitive.Content> & { shortcut?: React.ReactNode }) {
  return (
    <TooltipPrimitive.Portal>
      <TooltipPrimitive.Content
        data-slot="tooltip-content"
        sideOffset={sideOffset}
        className={cn(
          "z-(--z-tooltip) inline-flex max-w-xs items-center gap-2 rounded-sm bg-surface-inverse px-2 py-1 dark:shadow-popover text-xs font-medium text-text-on-inverse data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=delayed-open]:animate-in data-[state=delayed-open]:fade-in-0",
          className,
        )}
        {...props}
      >
        {children}
        {shortcut !== undefined && (
          <span data-slot="tooltip-shortcut" className="text-text-faint">
            {shortcut}
          </span>
        )}
      </TooltipPrimitive.Content>
    </TooltipPrimitive.Portal>
  );
}
// ANCHOR_END: tooltip_content

export { Tooltip, TooltipContent, TooltipTrigger };
