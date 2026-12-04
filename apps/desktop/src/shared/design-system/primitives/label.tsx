// design-ref: settings-row, account-connect | onboarding-welcome "Email" field label (small, muted, above the input)
import * as React from "react";
import { Label as LabelPrimitive } from "radix-ui";

import { cn } from "../cn";

function Label({ className, ...props }: React.ComponentProps<typeof LabelPrimitive.Root>) {
  return (
    <LabelPrimitive.Root
      data-slot="label"
      className={cn(
        "flex items-center gap-2 text-xs font-label text-text-muted select-none group-data-[disabled=true]:opacity-50 peer-disabled:cursor-not-allowed peer-disabled:opacity-50",
        className,
      )}
      {...props}
    />
  );
}

export { Label };
