// design-ref: settings-row, search-bar, view-editor | Figma Page 2 comment input, Figma Page 1 checkbox, onboarding-welcome email field
import {
  Checkbox,
  cn,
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

/** Every form control in its states, with a label and helper text like the sign-in form. */
export function FormEntry() {
  return (
    <PreviewEntry title="Form controls">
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
        <Textarea className="w-96" placeholder="Write a comment…" aria-label="comment" />
      </PreviewRow>
      <PreviewRow label="checkbox">
        <Checkbox aria-label="unchecked" />
        <Checkbox aria-label="checked" defaultChecked />
        <Checkbox aria-label="focused" className={cn("force-focus")} />
        <Checkbox aria-label="disabled" disabled defaultChecked />
      </PreviewRow>
      <PreviewRow label="radio">
        <RadioGroup defaultValue="split" className="flex gap-4" aria-label="Layout">
          {["list", "split", "full"].map((value) => (
            <Label key={value} className="text-sm text-text-primary">
              <RadioGroupItem value={value} />
              {value}
            </Label>
          ))}
        </RadioGroup>
      </PreviewRow>
      <PreviewRow label="switch">
        <Switch aria-label="off" />
        <Switch aria-label="on" defaultChecked />
        <Switch aria-label="disabled" disabled defaultChecked />
      </PreviewRow>
      <PreviewRow label="select">
        <Select defaultValue="week">
          <SelectTrigger aria-label="Group by">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="day">Day</SelectItem>
            <SelectItem value="week">Week</SelectItem>
            <SelectItem value="month">Month</SelectItem>
          </SelectContent>
        </Select>
      </PreviewRow>
    </PreviewEntry>
  );
}
