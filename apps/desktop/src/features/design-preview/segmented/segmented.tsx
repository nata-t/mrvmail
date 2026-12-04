// design-ref: list-header, tab-bar | U19 (segmented controls); ToggleGroup primitive (2.4.1)
import { ToggleGroup, ToggleGroupItem } from "@/shared/design-system";

export interface SegmentedProps<T extends string | number> {
  label: string;
  options: readonly T[];
  value: T;
  onChange: (value: T) => void;
  format?: (value: T) => string;
}

/** A labelled single-choice group: one option is always on. */
export function Segmented<T extends string | number>({
  label,
  options,
  value,
  onChange,
  format = String,
}: SegmentedProps<T>) {
  return (
    <div className="flex items-center gap-1">
      <span className="pr-1 text-xs text-text-muted">{label}</span>
      <ToggleGroup
        type="single"
        size="xs"
        aria-label={label}
        value={String(value)}
        onValueChange={(next) => {
          const option = options.find((o) => String(o) === next);
          if (option !== undefined) onChange(option);
        }}
      >
        {options.map((option) => (
          <ToggleGroupItem key={option} value={String(option)}>
            {format(option)}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
    </div>
  );
}
