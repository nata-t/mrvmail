// design-ref: list-header, tab-bar | U19 (segmented controls); toggles have no reference (missing-reference)
import { cn, Icon, Toggle, ToggleGroup, ToggleGroupItem } from "@/shared/design-system";

import { PreviewEntry, PreviewRow, previewStates } from "./preview-grid";

const sizes = ["xs", "sm", "md"] as const;

/** Toggles off and on in each size and state, and a single-choice group. */
export function ToggleEntry() {
  return (
    <PreviewEntry title="Toggle and toggle group">
      <PreviewRow label="off / on">
        {sizes.map((size) => (
          <span key={size} className="flex gap-1">
            <Toggle size={size}>{size}</Toggle>
            <Toggle size={size} defaultPressed>
              {size}
            </Toggle>
          </span>
        ))}
      </PreviewRow>
      <PreviewRow label="states">
        {previewStates.map((state) => (
          <Toggle key={state.label} className={cn(state.className)} disabled={"disabled" in state}>
            {state.label}
          </Toggle>
        ))}
        <Toggle aria-label="Star" size="sm">
          <Icon name="star" size="md" />
        </Toggle>
      </PreviewRow>
      <PreviewRow label="group">
        <ToggleGroup type="single" defaultValue="split" size="sm" aria-label="Reading pane">
          <ToggleGroupItem value="list">List</ToggleGroupItem>
          <ToggleGroupItem value="split">Split</ToggleGroupItem>
          <ToggleGroupItem value="full">Full</ToggleGroupItem>
        </ToggleGroup>
      </PreviewRow>
    </PreviewEntry>
  );
}
