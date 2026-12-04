// design-ref: loading-state | no capture (missing-reference): placeholder blocks in the hover fill with the small radius; still, since pulsing is not part of the reference look
import * as React from "react";

import { cn } from "../cn";

/** A still placeholder block; size it with width and height classes. */
function Skeleton({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="skeleton"
      aria-hidden
      className={cn("rounded-sm bg-surface-hover", className)}
      {...props}
    />
  );
}

export { Skeleton };
