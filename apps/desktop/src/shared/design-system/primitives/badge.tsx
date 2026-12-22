// design-ref: label-pill, sidebar-item, sync-status, account-connect | L-pill-neutral sender pill (#f0f0ee / #615f5c, height ≈ 20, padding 6, radius 3); sidebar-item counts ("99+", muted, no fill); accent count derived
import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { Slot } from "radix-ui";

import { cn } from "../cn";

// ANCHOR: badge_variants
const badgeVariants = cva(
  "inline-flex shrink-0 items-center gap-1 text-xs font-medium whitespace-nowrap tabular-nums [&_svg]:shrink-0",
  {
    variants: {
      variant: {
        neutral: "h-5 rounded-xs bg-pill-neutral px-1.5 text-pill-neutral-text",
        count: "text-text-muted",
        accent: "h-4 min-w-4 justify-center rounded-full bg-primary px-1 text-accent-text",
        // The label pill in the red tag hue: "Not encrypted" on account-connect (derived).
        danger: "h-5 rounded-xs bg-tag-red px-1.5 text-tag-red-text",
      },
    },
    defaultVariants: { variant: "neutral" },
  },
);
// ANCHOR_END: badge_variants

function Badge({
  className,
  variant,
  asChild = false,
  ...props
}: React.ComponentProps<"span"> & VariantProps<typeof badgeVariants> & { asChild?: boolean }) {
  const Comp = asChild ? Slot.Root : "span";
  return (
    <Comp
      data-slot="badge"
      data-variant={variant ?? "neutral"}
      className={cn(badgeVariants({ variant }), className)}
      {...props}
    />
  );
}

export { Badge, badgeVariants };
