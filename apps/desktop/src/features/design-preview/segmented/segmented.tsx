// design-ref: list-header | U19 (tab and segmented controls); refined with toggle-group in 2.4.1
import { Button } from "@/shared/design-system";

export interface SegmentedProps<T extends string | number> {
  label: string;
  options: readonly T[];
  value: T;
  onChange: (value: T) => void;
  format?: (value: T) => string;
}

/** A labelled row of buttons, one pressed. */
export function Segmented<T extends string | number>({
  label,
  options,
  value,
  onChange,
  format = String,
}: SegmentedProps<T>) {
  return (
    <div role="group" aria-label={label} className="flex items-center gap-1">
      <span className="pr-1 text-xs text-text-muted">{label}</span>
      {options.map((option) => (
        <Button
          key={option}
          size="xs"
          variant={option === value ? "secondary" : "ghost"}
          aria-pressed={option === value}
          onClick={() => {
            onChange(option);
          }}
        >
          {format(option)}
        </Button>
      ))}
    </div>
  );
}
