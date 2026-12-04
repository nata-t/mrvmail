// design-ref: dropdown-menu, composer-toolbar | slash menu and dropdown-menu__open__dark__01 (raised surface, popover shadow or 1px dark edge, radius ≈ 9)
import * as React from "react";
import { Popover as PopoverPrimitive } from "radix-ui";

import { cn } from "../cn";

const Popover = PopoverPrimitive.Root;
const PopoverTrigger = PopoverPrimitive.Trigger;
const PopoverAnchor = PopoverPrimitive.Anchor;

// ANCHOR: floating_classes
/** The floating panel shared by popover and hover card. */
export const floatingClasses =
  "z-(--z-popover) rounded-md bg-popover text-popover-foreground shadow-popover outline-none data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=closed]:animate-out data-[state=closed]:fade-out-0";
// ANCHOR_END: floating_classes

function PopoverContent({
  className,
  align = "center",
  sideOffset = 4,
  ...props
}: React.ComponentProps<typeof PopoverPrimitive.Content>) {
  return (
    <PopoverPrimitive.Portal>
      <PopoverPrimitive.Content
        data-slot="popover-content"
        align={align}
        sideOffset={sideOffset}
        className={cn(floatingClasses, "w-72 p-3 text-sm", className)}
        {...props}
      />
    </PopoverPrimitive.Portal>
  );
}

export { Popover, PopoverAnchor, PopoverContent, PopoverTrigger };
