// design-ref: date-group-header | inbox-list__grouped__dark__01 ("Starred", "[Gmail]/Important": the heading in --text-muted at the sender column, a --divider line under it, more space above than below); count in --text-muted like the list header's
export interface GroupHeaderProps {
  label: string;
  /** Messages in the group. */
  count: number;
}

// ANCHOR: group_header
/** The heading above a group of rows ("Today", "2025", a sender). Not selectable. */
export function GroupHeader({ label, count }: GroupHeaderProps) {
  return (
    <div
      role="presentation"
      data-slot="group-header"
      className="flex h-(--row-height) items-end gap-2 border-b border-divider px-4 pb-1.5 text-sm text-text-muted select-none"
    >
      <span className="ms-7 truncate">{label}</span>
      <span className="tabular-nums">{count}</span>
    </div>
  );
}
// ANCHOR_END: group_header
