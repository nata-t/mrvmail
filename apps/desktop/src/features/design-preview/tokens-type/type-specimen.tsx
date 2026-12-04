// design-ref: contact-card, thread-view | contact-card__side-panel__light__01 (Figma Page 2 right panel, Inter at 1x): "Page overview" 12/568, property rows Inter Medium 14 "auto" line height 20 apart, columns 10 apart; comment text Inter Medium 14/1.5
import { Icon, type IconName } from "@/shared/design-system";

// The panel's own demo content, so the overlay compares the same glyphs.
const rows: { icon: IconName; label: string; value: string }[] = [
  { icon: "user", label: "Created by", value: "Jane Doe" },
  { icon: "calendar", label: "Created at", value: "3 Jan, 2025" },
  { icon: "compose", label: "Last edits", value: "Just now" },
  { icon: "file", label: "Word count", value: "90" },
  { icon: "link", label: "Access", value: "Shared with 5 users" },
];

// ANCHOR: type_specimen
/**
 * The first block of Figma Page 2's right panel, rebuilt from tokens at 1x.
 * Open contact-card__side-panel__light__01 in the overlay (onion skin) to
 * compare the type: sizes, weights, line heights and spacing.
 */
export function TypeSpecimen() {
  return (
    <div
      data-specimen="page-2-panel"
      className="flex w-(--side-panel-width) flex-col gap-6 bg-surface-sunken pt-4 pr-6 pb-6 pl-4"
    >
      <p className="text-xs leading-auto font-label-strong text-text-muted">Page overview</p>
      <dl className="flex flex-col gap-5">
        {rows.map((row) => (
          <div key={row.label} className="grid grid-cols-2 gap-2.5">
            <dt className="flex items-center gap-2 text-sm leading-auto font-medium text-text-muted">
              <Icon name={row.icon} size="sm" />
              {row.label}
            </dt>
            <dd className="text-sm leading-auto font-medium text-text-primary">{row.value}</dd>
          </div>
        ))}
      </dl>
      <p data-specimen="comment" className="text-sm font-medium text-text-secondary">
        Great outline! Are you considering integrating AI for task prioritization?
      </p>
    </div>
  );
}
// ANCHOR_END: type_specimen
