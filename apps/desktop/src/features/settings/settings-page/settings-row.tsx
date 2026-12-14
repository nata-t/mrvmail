// design-ref: settings-row | onboarding-welcome__sign-in__light__01 (form controls, 14px labels); U10 fig:SMhKvO:2:26722 (Contact Sales: label over helper text beside its control); U5 document rhythm: 14px --text-primary label, 12px --text-muted description, control on the right, --divider between rows
import { useId, type ReactNode } from "react";

export interface SettingsRowProps {
  label: string;
  description?: string;
  /** The control: a select, a switch, a segmented toggle. It gets the label's id. */
  control: (labelId: string) => ReactNode;
}

// ANCHOR: settings_row
/** One setting: what it is on the left, how to change it on the right. */
export function SettingsRow({ label, description, control }: SettingsRowProps) {
  const labelId = useId();
  const descriptionId = useId();
  return (
    <div
      role="group"
      aria-labelledby={labelId}
      aria-describedby={description ? descriptionId : undefined}
      className="flex items-center gap-6 border-b border-divider py-4 last:border-b-0"
    >
      <div className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span id={labelId} className="text-sm font-label text-text-primary">
          {label}
        </span>
        {description && (
          <span id={descriptionId} className="text-xs text-text-muted">
            {description}
          </span>
        )}
      </div>
      <div className="shrink-0">{control(labelId)}</div>
    </div>
  );
}
// ANCHOR_END: settings_row
