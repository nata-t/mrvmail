// design-ref: settings-row, search-bar, view-editor | Figma Page 2 comment input, Figma Page 1 checkbox, onboarding-welcome email field
import {
  Checkbox,
  Input,
  Label,
  RadioGroup,
  RadioGroupItem,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  Switch,
  Textarea,
} from "@/shared/design-system";

import { PreviewEntry, PreviewRow } from "./preview-grid";

/** Text fields: a labelled field like the sign-in form, then each state. */
function TextFieldRows() {
  return (
    <>
      <PreviewRow label="input">
        <div className="flex w-72 flex-col gap-1.5">
          <Label htmlFor="preview-email">Email</Label>
          <Input id="preview-email" placeholder="Enter your email address…" />
          <p className="text-xs text-text-faint">Use the address you send mail from.</p>
        </div>
        <Input className="w-48 force-focus" defaultValue="focus" aria-label="focused input" />
        <Input className="w-48" disabled placeholder="disabled" aria-label="disabled input" />
        <Input className="w-48" aria-invalid defaultValue="invalid" aria-label="invalid input" />
      </PreviewRow>
      <PreviewRow label="textarea">
        <Textarea className="w-72" placeholder="Write a comment…" aria-label="comment" />
        <Textarea className="w-48 force-focus" defaultValue="focus" aria-label="focused comment" />
        <Textarea className="w-48" disabled placeholder="disabled" aria-label="disabled comment" />
      </PreviewRow>
    </>
  );
}

/** Choice controls, each off, on, focused and disabled. */
function ChoiceRows() {
  return (
    <>
      <PreviewRow label="checkbox">
        <Checkbox aria-label="unchecked" />
        <Checkbox aria-label="checked" defaultChecked />
        <Checkbox aria-label="focused" className="force-focus" />
        <Checkbox aria-label="disabled" disabled defaultChecked />
      </PreviewRow>
      <PreviewRow label="radio">
        <RadioGroup defaultValue="split" className="flex gap-4" aria-label="Layout">
          {["list", "split", "full"].map((value) => (
            <Label key={value} className="text-sm text-text-primary">
              <RadioGroupItem value={value} className={value === "full" ? "force-focus" : ""} />
              {value === "full" ? "full (focus)" : value}
            </Label>
          ))}
        </RadioGroup>
        <RadioGroup defaultValue="on" disabled aria-label="Disabled layout">
          <Label className="text-sm text-text-primary">
            <RadioGroupItem value="on" />
            disabled
          </Label>
        </RadioGroup>
      </PreviewRow>
      <PreviewRow label="switch">
        <Switch aria-label="off" />
        <Switch aria-label="on" defaultChecked />
        <Switch aria-label="focused switch" className="force-focus" />
        <Switch aria-label="disabled" disabled defaultChecked />
      </PreviewRow>
    </>
  );
}

const selectStates = [
  { label: "Group by", className: "" },
  { label: "Group by (focus)", className: "force-focus" },
  { label: "Group by (disabled)", className: "", disabled: true },
] as const;

/** Every form control in its states, with a label and helper text like the sign-in form. */
export function FormEntry() {
  return (
    <PreviewEntry title="Form controls">
      <TextFieldRows />
      <ChoiceRows />
      <PreviewRow label="select">
        {selectStates.map((state) => (
          <Select key={state.label} defaultValue="week" disabled={"disabled" in state}>
            <SelectTrigger aria-label={state.label} className={state.className}>
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="day">Day</SelectItem>
              <SelectItem value="week">Week</SelectItem>
              <SelectItem value="month">Month</SelectItem>
            </SelectContent>
          </Select>
        ))}
      </PreviewRow>
    </PreviewEntry>
  );
}
