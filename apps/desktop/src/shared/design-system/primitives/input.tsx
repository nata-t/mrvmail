// design-ref: settings-row, search-bar, composer-inline | Figma Page 2 comment input (fig:Ml8zBe:1:225), onboarding-welcome email field
import * as React from "react";

import { cn } from "../cn";

// ANCHOR: field_classes
// Shared by input, textarea and the select trigger. From the Figma comment
// input (white, 1px border at 10% black, radius 4) and the sign-in email field
// (same height as the buttons beside it, so 32 at md). Focus is derived.
export const fieldClasses =
  "w-full min-w-0 rounded-sm border border-border-strong bg-surface-base text-sm text-text-primary transition-colors outline-none placeholder:text-text-placeholder focus-visible:border-primary focus-visible:ring-2 focus-visible:ring-focus-ring disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-danger";
// ANCHOR_END: field_classes

function Input({ className, type, ...props }: React.ComponentProps<"input">) {
  return (
    <input
      type={type}
      data-slot="input"
      className={cn(
        fieldClasses,
        "h-8 px-2.5",
        "file:border-0 file:bg-transparent file:text-sm",
        className,
      )}
      {...props}
    />
  );
}

export { Input };
