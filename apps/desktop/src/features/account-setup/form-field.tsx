// design-ref: account-connect, settings-row | U7 screenshots/onboarding-welcome__sign-in__light__01 ("Email" label above the field, faint helper text below); U10 figma-export/contact-sales-page (labels above fields)
import type { ReactNode } from "react";

import { cn, Label } from "@/shared/design-system";

export interface FormFieldProps {
  /** The control's id, so the label names it. */
  id: string;
  label: string;
  /** Faint text under the control; an error replaces it. */
  helper?: string | undefined;
  error?: string | undefined;
  className?: string;
  children: ReactNode;
}

/** A label above its control, with helper text or the error below. */
export function FormField({ id, label, helper, error, className, children }: FormFieldProps) {
  return (
    <div className={cn("flex min-w-0 flex-col gap-1.5", className)}>
      <Label htmlFor={id}>{label}</Label>
      {children}
      {error ? (
        <p id={`${id}-error`} className="text-xs text-danger">
          {error}
        </p>
      ) : (
        helper && <p className="text-xs text-text-faint">{helper}</p>
      )}
    </div>
  );
}
