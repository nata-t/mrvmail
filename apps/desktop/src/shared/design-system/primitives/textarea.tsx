// design-ref: composer-inline, signature-editor, settings-row | Figma Page 2 comment input (fig:Ml8zBe:1:225: 14 / 1.5, padding 16 × 12)
import * as React from "react";

import { cn } from "../cn";
import { fieldClasses } from "./input";

function Textarea({ className, ...props }: React.ComponentProps<"textarea">) {
  return (
    <textarea
      data-slot="textarea"
      className={cn(
        fieldClasses,
        "field-sizing-content min-h-20 px-2.5 py-2 leading-normal",
        className,
      )}
      {...props}
    />
  );
}

export { Textarea };
