// design-ref: list-header, composer-toolbar, tab-bar | shadcn toggle (decision 0004), restyled like the ghost button; "on" uses the selected-nav fill (catalog.md § sidebar-item)
import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { Toggle as TogglePrimitive } from "radix-ui";

import { cn } from "../cn";

// A pressed toggle looks like a selected sidebar row; hover and focus match
// the ghost button. No reference shows a toggle (missing-reference).
const toggleVariants = cva(
  "inline-flex shrink-0 items-center justify-center rounded-sm font-medium tracking-label whitespace-nowrap text-text-muted transition-colors outline-none select-none hover:bg-surface-hover hover:text-text-primary focus-visible:ring-2 focus-visible:ring-focus-ring disabled:pointer-events-none disabled:opacity-50 data-[state=on]:bg-surface-selected-nav data-[state=on]:text-text-primary [&_svg]:pointer-events-none [&_svg]:shrink-0",
  {
    variants: {
      variant: {
        default: "bg-transparent",
        outline: "border border-border-subtle bg-surface-base",
      },
      size: {
        xs: "h-6 min-w-6 gap-1 px-2 text-xs",
        sm: "h-7 min-w-7 gap-1.5 px-2.5 text-xs",
        md: "h-8 min-w-8 gap-2 px-3 text-sm",
      },
    },
    defaultVariants: {
      variant: "default",
      size: "md",
    },
  },
);

function Toggle({
  className,
  variant,
  size,
  ...props
}: React.ComponentProps<typeof TogglePrimitive.Root> & VariantProps<typeof toggleVariants>) {
  return (
    <TogglePrimitive.Root
      data-slot="toggle"
      className={cn(toggleVariants({ variant, size, className }))}
      {...props}
    />
  );
}

export { Toggle, toggleVariants };
