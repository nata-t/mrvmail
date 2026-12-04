// design-ref: sidebar-account-switcher, contact-card, inbox-row | reader-split__selected__light__01 account avatar (circle ≈ 21 at 1.25 scale); Figma Page 2 comment avatar (24 × 24, radius 4); xs 16 derived for dense rows
import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { Avatar as AvatarPrimitive } from "radix-ui";

import { cn } from "../cn";

// ANCHOR: avatar_variants
// People are circles (the account switcher); things that belong to a page,
// such as a comment author in Figma Page 2, are rounded squares.
const avatarVariants = cva(
  "relative flex shrink-0 overflow-hidden bg-pill-neutral text-pill-neutral-text select-none",
  {
    variants: {
      size: {
        xs: "size-4 text-xs",
        sm: "size-5 text-xs",
        md: "size-6 text-xs",
        lg: "size-8 text-sm",
      },
      shape: {
        circle: "rounded-full",
        square: "rounded-sm",
      },
    },
    defaultVariants: { size: "md", shape: "circle" },
  },
);
// ANCHOR_END: avatar_variants

function Avatar({
  className,
  size,
  shape,
  ...props
}: React.ComponentProps<typeof AvatarPrimitive.Root> & VariantProps<typeof avatarVariants>) {
  return (
    <AvatarPrimitive.Root
      data-slot="avatar"
      data-shape={shape ?? "circle"}
      className={cn(avatarVariants({ size, shape }), className)}
      {...props}
    />
  );
}

function AvatarImage({ className, ...props }: React.ComponentProps<typeof AvatarPrimitive.Image>) {
  return (
    <AvatarPrimitive.Image
      data-slot="avatar-image"
      className={cn("aspect-square size-full object-cover", className)}
      {...props}
    />
  );
}

/** Initials on the neutral pill fill, shown until (or instead of) the image. */
function AvatarFallback({
  className,
  ...props
}: React.ComponentProps<typeof AvatarPrimitive.Fallback>) {
  return (
    <AvatarPrimitive.Fallback
      data-slot="avatar-fallback"
      className={cn("flex size-full items-center justify-center font-medium uppercase", className)}
      {...props}
    />
  );
}

export { Avatar, AvatarFallback, AvatarImage, avatarVariants };
