// design-ref: error-state, sync-status | inbox-list__snippets__light__01 sidebar notice card (raised card on the sidebar, medium title, muted text, accent link, round close button)
import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";

import { cn } from "../cn";
import { Icon } from "../icons/icon";
import { Button } from "./button";

// ANCHOR: alert_variants
// The notice card in the sidebar of the light capture: a raised card with a
// subtle edge, a medium title, muted text and a link. An icon, when given,
// sits left of the text; danger colors the icon and title.
const alertVariants = cva(
  "relative grid w-full items-start gap-y-1 rounded-md border border-border-subtle bg-surface-raised p-3 text-sm has-[>svg]:grid-cols-[auto_1fr] has-[>svg]:gap-x-2.5 has-[>[data-slot=alert-close]]:pr-10 [&>svg]:row-span-2 [&>svg]:mt-0.5 has-[>svg]:[&>:not(svg)]:col-start-2",
  {
    variants: {
      variant: {
        default: "[&>svg]:text-text-muted",
        danger: "[&>svg]:text-danger [&>[data-slot=alert-title]]:text-danger",
      },
    },
    defaultVariants: { variant: "default" },
  },
);
// ANCHOR_END: alert_variants

function Alert({
  className,
  variant,
  ...props
}: React.ComponentProps<"div"> & VariantProps<typeof alertVariants>) {
  return (
    <div
      data-slot="alert"
      role="alert"
      className={cn(alertVariants({ variant }), className)}
      {...props}
    />
  );
}

function AlertTitle({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="alert-title"
      className={cn("font-medium text-text-primary", className)}
      {...props}
    />
  );
}

function AlertDescription({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div data-slot="alert-description" className={cn("text-text-muted", className)} {...props} />
  );
}

/** The round close button in the card's corner. */
function AlertClose({ className, ...props }: React.ComponentProps<"button">) {
  return (
    <Button
      data-slot="alert-close"
      variant="subtle"
      size="xs"
      iconOnly
      aria-label="Dismiss"
      className={cn("absolute top-2.5 right-2.5 size-5 rounded-full", className)}
      {...props}
    >
      <Icon name="close" size="xs" />
    </Button>
  );
}

export { Alert, AlertClose, AlertDescription, AlertTitle };
