// design-ref: settings-row, row-selected, thread-view | Figma Page 1 checkbox (check-box/light: 18, radius 4, 1px ink border; checked #2eaadc)
import * as React from "react";
import { Checkbox as CheckboxPrimitive } from "radix-ui";

import { cn } from "../cn";
import { Icon } from "../icons/icon";

// ANCHOR: checkbox
// Exactly the Figma checkbox: 18 × 18, radius 4, a 1px border in the ink
// color, filled with --check when checked and a white check inside.
function Checkbox({ className, ...props }: React.ComponentProps<typeof CheckboxPrimitive.Root>) {
  return (
    <CheckboxPrimitive.Root
      data-slot="checkbox"
      className={cn(
        "peer inline-flex size-4.5 shrink-0 items-center justify-center rounded-sm border border-text-primary bg-surface-base text-accent-text outline-none transition-colors focus-visible:ring-2 focus-visible:ring-focus-ring disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-danger data-[state=checked]:border-check data-[state=checked]:bg-check",
        className,
      )}
      {...props}
    >
      <CheckboxPrimitive.Indicator
        data-slot="checkbox-indicator"
        className="grid place-content-center"
      >
        <Icon name="check" size="xs" />
      </CheckboxPrimitive.Indicator>
    </CheckboxPrimitive.Root>
  );
}
// ANCHOR_END: checkbox

export { Checkbox };
