// design-ref: list-header, composer-toolbar, row-hover-actions, dialog | catalog.md § list-header ("Auto label"), composer-toolbar (Send)
import { Button, cn, Icon } from "@/shared/design-system";

import { PreviewEntry, PreviewRow, previewStates } from "./preview-grid";

const variants = ["primary", "secondary", "ghost", "subtle", "danger", "link"] as const;
const sizes = ["xs", "sm", "md"] as const;

// ANCHOR: button_entry
/** Every button variant in every size and state, plus the reference look-alikes. */
export function ButtonEntry() {
  return (
    <PreviewEntry title="Button">
      {variants.map((variant) => (
        <PreviewRow key={variant} label={variant}>
          {sizes.map((size) => (
            <Button key={size} variant={variant} size={size}>
              {size}
            </Button>
          ))}
          {previewStates.slice(1).map((state) => (
            <Button
              key={state.label}
              variant={variant}
              className={cn(state.className)}
              disabled={"disabled" in state}
            >
              {state.label}
            </Button>
          ))}
          <Button variant={variant} iconOnly size="sm" aria-label={`${variant} icon`}>
            <Icon name="archive" size="sm" />
          </Button>
        </PreviewRow>
      ))}
      <PreviewRow label="references">
        <Button variant="secondary" data-reference="auto-label">
          <Icon name="label" size="sm" />
          Auto label
        </Button>
        <Button variant="primary" size="sm" data-reference="send">
          Send
        </Button>
        <span className="flex gap-1">
          {(["archive", "trash", "snooze", "label", "more"] as const).map((name) => (
            <Button key={name} variant="ghost" iconOnly size="sm" aria-label={name}>
              <Icon name={name} size="md" />
            </Button>
          ))}
        </span>
      </PreviewRow>
    </PreviewEntry>
  );
}
// ANCHOR_END: button_entry
