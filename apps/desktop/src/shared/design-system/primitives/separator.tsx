// design-ref: reader-split, app-frame | reader-split__selected__light__01 (1px lines: reader header divider #f5f5f5 → --divider, pane split ≈ #ededed → --border-subtle)
import * as React from "react";
import { Separator as SeparatorPrimitive } from "radix-ui";

import { cn } from "../cn";

/**
 * A 1px line. "divider" is the faint line between a header and its content;
 * "border" is the stronger line between panes.
 */
function Separator({
  className,
  orientation = "horizontal",
  decorative = true,
  tone = "divider",
  ...props
}: React.ComponentProps<typeof SeparatorPrimitive.Root> & { tone?: "divider" | "border" }) {
  return (
    <SeparatorPrimitive.Root
      data-slot="separator"
      data-tone={tone}
      decorative={decorative}
      orientation={orientation}
      className={cn(
        "shrink-0 data-[orientation=horizontal]:h-px data-[orientation=horizontal]:w-full data-[orientation=vertical]:w-px data-[orientation=vertical]:self-stretch",
        tone === "divider" ? "bg-divider" : "bg-border-subtle",
        className,
      )}
      {...props}
    />
  );
}

export { Separator };
