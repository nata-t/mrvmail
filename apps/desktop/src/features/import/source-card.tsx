// design-ref: import-wizard, dialog | fig:SMhKvO:2:21104 "Switch from Evernote" option card (1px 10% edge, radius 6, 16 padding, icon over a bold title, muted description; values in catalog.md) drawn with the Card primitive's classes; U1 icons
import { cn, Icon, RadioGroupItem } from "@/shared/design-system";

import type { SourceOption } from "./import-sources";

export interface SourceCardProps {
  option: SourceOption;
  selected: boolean;
}

/** One source kind as a card; the whole card picks it. */
export function SourceCard({ option, selected }: SourceCardProps) {
  const id = `import-source-${option.kind}`;
  return (
    <label
      htmlFor={id}
      data-slot="import-source"
      className={cn(
        "flex cursor-default flex-col gap-2 rounded-md border border-border-subtle bg-surface-raised p-4 transition-colors hover:bg-surface-hover",
        selected && "border-check",
      )}
    >
      <span className="flex items-center justify-between">
        <Icon name={option.icon} size="lg" />
        <RadioGroupItem id={id} value={option.kind} aria-label={option.title} />
      </span>
      <span className="text-sm font-semibold text-text-primary">{option.title}</span>
      <span className="text-xs text-text-muted">{option.description}</span>
    </label>
  );
}
