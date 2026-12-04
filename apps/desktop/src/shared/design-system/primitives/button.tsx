// design-ref: list-header, composer-toolbar, row-hover-actions, dialog | shadcn button (decision 0004), restyled from catalog.md § list-header ("Auto label"), composer-toolbar (Send), onboarding-welcome (Continue)
import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { Slot } from "radix-ui";

import { cn } from "../cn";

// ANCHOR: button_variants
// Measured from the references (catalog.md § list-header, composer-toolbar):
// the "Auto label" button is 32 tall, 12 padding, 8 between icon and label,
// radius ≈ 6, a 1px subtle border and a soft shadow; Send and Continue are
// accent fills with tight corners. Hover, focus and danger are derived.
const buttonVariants = cva(
  "group/button inline-flex shrink-0 items-center justify-center border border-transparent font-medium tracking-label whitespace-nowrap transition-colors outline-none select-none focus-visible:ring-2 focus-visible:ring-focus-ring disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
  {
    variants: {
      variant: {
        primary: "rounded-sm bg-primary text-primary-foreground hover:bg-accent-hover",
        secondary:
          "rounded-button border-border-subtle bg-surface-base text-text-control shadow-control hover:bg-surface-hover [&_svg]:text-text-muted",
        ghost:
          "rounded-sm text-text-muted hover:bg-surface-hover hover:text-text-primary aria-expanded:bg-surface-hover",
        subtle: "rounded-sm bg-surface-hover text-text-primary hover:bg-surface-selected-nav",
        danger: "rounded-sm bg-danger text-accent-text hover:opacity-90",
        link: "rounded-sm text-primary underline-offset-4 hover:underline",
      },
      size: {
        xs: "h-6 gap-1 px-2 text-xs",
        sm: "h-7 gap-1.5 px-2.5 text-xs",
        md: "h-8 gap-2 px-3 text-sm",
      },
      iconOnly: {
        true: "px-0",
        false: "",
      },
    },
    compoundVariants: [
      { iconOnly: true, size: "xs", className: "w-6" },
      { iconOnly: true, size: "sm", className: "w-7" },
      { iconOnly: true, size: "md", className: "w-8" },
    ],
    defaultVariants: {
      variant: "primary",
      size: "md",
      iconOnly: false,
    },
  },
);
// ANCHOR_END: button_variants

export type ButtonProps = React.ComponentProps<"button"> &
  VariantProps<typeof buttonVariants> & {
    /** Render the child element (a link, say) with the button's look. */
    asChild?: boolean;
  };

function Button({ className, variant, size, iconOnly, asChild = false, ...props }: ButtonProps) {
  const Comp = asChild ? Slot.Root : "button";
  return (
    <Comp
      data-slot="button"
      data-variant={variant ?? "primary"}
      data-size={size ?? "md"}
      className={cn(buttonVariants({ variant, size, iconOnly, className }))}
      {...props}
    />
  );
}

export { Button, buttonVariants };
