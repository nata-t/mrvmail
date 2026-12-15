// design-ref: inbox-row | missing-reference: Notion Mail's list shows a thread's count ("EmakiCMS 2", inbox-list__grouped__dark__01) but no open/close control; a ghost xs IconButton with the U1 chevrons after the count, as Thunderbird's twisty sits by the thread
import { IconButton } from "@/shared/design-system";

export interface ThreadToggleProps {
  expanded: boolean;
  onToggle: () => void;
}

/** Opens or closes a thread row. It doesn't select the row it sits in. */
export function ThreadToggle({ expanded, onToggle }: ThreadToggleProps) {
  return (
    <IconButton
      icon={expanded ? "chevron-down" : "chevron-right"}
      label={expanded ? "Collapse thread" : "Expand thread"}
      size="xs"
      aria-expanded={expanded}
      className="shrink-0"
      onClick={(event) => {
        event.stopPropagation();
        onToggle();
      }}
      onDoubleClick={(event) => {
        event.stopPropagation();
      }}
    />
  );
}
