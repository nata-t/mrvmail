// design-ref: onboarding-welcome, account-connect | U7 screenshots/onboarding-welcome__sign-in__light__01 (a centred 330 column: the art, then a 24px bold heading over a faint subtitle of the same size, then the form); U10 figma-export/contact-sales-page (the wider 440 form column)
import type { ReactNode } from "react";

import { Button, cn, Icon } from "@/shared/design-system";

export interface SetupColumnProps {
  /** The drawing or icon above the heading. */
  art?: ReactNode;
  title: ReactNode;
  subtitle?: ReactNode;
  /** "narrow" is the sign-in column; "form" the Contact Sales form column. */
  width?: "narrow" | "form";
  /** Adds a Back button above the heading (`previousStep`). */
  onBack?: (() => void) | undefined;
  children: ReactNode;
}

// ANCHOR: setup_column
/** One Add Account screen: a column centred in the tab, scrolling when the window is short. */
export function SetupColumn({
  art,
  title,
  subtitle,
  width = "narrow",
  onBack,
  children,
}: SetupColumnProps) {
  return (
    <div className="flex h-full overflow-y-auto bg-surface-base px-4">
      <div
        className={cn(
          "m-auto flex w-full flex-col gap-6 py-10",
          width === "narrow" ? "max-w-(--onboarding-width)" : "max-w-(--form-width)",
        )}
      >
        {onBack && (
          <Button variant="ghost" size="sm" className="-ms-2.5 self-start" onClick={onBack}>
            <Icon name="arrow-left" size="sm" />
            Back
          </Button>
        )}
        {art && <div className="flex justify-center">{art}</div>}
        <div className="flex flex-col">
          <h1 className="text-xl font-bold text-balance text-text-primary">{title}</h1>
          {subtitle && (
            <p className="text-xl font-semibold text-balance text-text-faint">{subtitle}</p>
          )}
        </div>
        {children}
      </div>
    </div>
  );
}
// ANCHOR_END: setup_column
