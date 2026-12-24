// design-ref: settings-row, settings-modal | settings-row.tsx rows (14px label over a 12px muted description, control on the right, --divider between rows); U10 fig:SMhKvO:2:26722 Contact Sales (a field or select beside its label); switch.tsx, select.tsx, input.tsx primitives
import { SettingsRow } from "@/features/settings";
import {
  Input,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  Switch,
} from "@/shared/design-system";

interface RowText {
  label: string;
  description?: string;
}

/** An on/off setting, saved as it flips. */
export function SwitchRow({
  label,
  description,
  checked,
  onChange,
}: RowText & { checked: boolean; onChange: (checked: boolean) => void }) {
  return (
    <SettingsRow
      label={label}
      {...(description ? { description } : {})}
      control={(labelId) => (
        <Switch aria-labelledby={labelId} checked={checked} onCheckedChange={onChange} />
      )}
    />
  );
}

export interface Option<T extends string> {
  value: T;
  label: string;
}

/** One of a few choices, saved as it changes. */
export function SelectRow<T extends string>({
  label,
  description,
  value,
  options,
  onChange,
}: RowText & { value: T; options: readonly Option<T>[]; onChange: (value: T) => void }) {
  return (
    <SettingsRow
      label={label}
      {...(description ? { description } : {})}
      control={(labelId) => (
        <Select
          value={value}
          onValueChange={(next) => {
            const picked = options.find((option) => option.value === next);
            if (picked) onChange(picked.value);
          }}
        >
          <SelectTrigger aria-labelledby={labelId} className="w-56">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {options.map((option) => (
              <SelectItem key={option.value} value={option.value}>
                {option.label}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      )}
    />
  );
}

/** Free text, saved when the field loses focus or Enter is pressed. */
export function TextRow({
  label,
  description,
  value,
  placeholder,
  onSave,
}: RowText & { value: string; placeholder?: string; onSave: (value: string) => void }) {
  return (
    <SettingsRow
      label={label}
      {...(description ? { description } : {})}
      control={(labelId) => (
        <Input
          // A new saved value replaces what the field shows.
          key={value}
          aria-labelledby={labelId}
          className="w-56"
          defaultValue={value}
          placeholder={placeholder}
          onBlur={(event) => {
            const next = event.currentTarget.value.trim();
            if (next !== value) onSave(next);
          }}
          onKeyDown={(event) => {
            if (event.key === "Enter") event.currentTarget.blur();
          }}
        />
      )}
    />
  );
}

/** A folder choice. The pickers need the IMAP folder list, so they show the folder only. */
export function FolderRow({ label, description, folder }: RowText & { folder: string }) {
  return (
    <SettingsRow
      label={label}
      {...(description ? { description } : {})}
      control={(labelId) => (
        // TODO(phase-18.1.5): pick the Trash folder from the synced tree once folder actions exist.
        <Select value="current" disabled>
          <SelectTrigger aria-labelledby={labelId} className="w-56">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="current">{folder}</SelectItem>
          </SelectContent>
        </Select>
      )}
    />
  );
}
