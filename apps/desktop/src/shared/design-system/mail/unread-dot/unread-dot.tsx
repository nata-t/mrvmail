// design-ref: inbox-row, sidebar-item | inbox-list__default__light__01 unread dot (8 file px at 1.25 → 6px, #4380da → --unread); dark #2a8fe3 → --unread
import { cn } from "../../cn";

export interface UnreadDotProps {
  /** Whether the message is unread; a read message shows an empty slot. */
  unread: boolean;
  /**
   * Makes the dot a button that flips the read state, like the read-status
   * button in Thunderbird's thread pane (thread-row.mjs).
   */
  onToggle?: () => void;
  className?: string;
}

const dotClasses = "block size-1.5 rounded-full";

/** The 6px unread dot. Its slot keeps its width when read, so rows line up. */
export function UnreadDot({ unread, onToggle, className }: UnreadDotProps) {
  const dot = <span className={cn(dotClasses, unread ? "bg-unread" : "bg-transparent")} />;
  if (!onToggle) {
    return (
      <span
        data-slot="unread-dot"
        data-unread={unread}
        className={cn("flex size-4 shrink-0 items-center justify-center", className)}
        {...(unread ? { role: "img", "aria-label": "Unread" } : { "aria-hidden": true })}
      >
        {dot}
      </span>
    );
  }
  return (
    <button
      type="button"
      data-slot="unread-dot"
      data-unread={unread}
      aria-label={unread ? "Mark as read" : "Mark as unread"}
      onClick={onToggle}
      className={cn(
        "group/dot flex size-4 shrink-0 items-center justify-center rounded-full outline-none focus-visible:ring-2 focus-visible:ring-focus-ring",
        className,
      )}
    >
      <span
        className={cn(
          dotClasses,
          unread ? "bg-unread" : "bg-transparent group-hover/dot:bg-border-strong",
        )}
      />
    </button>
  );
}
