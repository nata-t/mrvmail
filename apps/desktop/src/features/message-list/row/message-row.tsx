// design-ref: inbox-row, row-selected | inbox-list__default__light__01 (one line: unread dot, sender column 256 bold when unread, subject, date right in --text-muted; rows --row-height), inbox-list__snippets__light__01 (snippet muted after the subject), reader-split__selected__light__01 (selected --surface-selected, radius ≈ 4, inset 12); unread-dot, U1 attachment icon; no sender avatar (missing-reference: Notion Mail's list has none)
import type { KeyboardEvent, MouseEvent, ReactNode } from "react";

import type { MessageRow as MessageRowData } from "@/shared/core-client";
import { cn, Icon, UnreadDot } from "@/shared/design-system";

import { fullTime, relativeTime } from "@/shared/format";

export interface MessageRowProps {
  message: MessageRowData;
  unread: boolean;
  /** Messages in the thread, for a collapsed thread row. */
  threadCount?: number | undefined;
  /** The open/close button of a thread row, after the count. */
  threadToggle?: ReactNode;
  /** A message inside an open thread: its sender sits further in. */
  indent?: boolean | undefined;
  selected: boolean;
  /** The one row in the Tab order (roving tabindex): the selected one, or the first. */
  focusable: boolean;
  /** "Now", so the time reads relative to one clock for the whole list. */
  now: number;
  onSelect?: (() => void) | undefined;
  /** Open in a tab: Enter or double-click; with Ctrl, in the background. */
  onOpen?: ((background: boolean) => void) | undefined;
}

// ANCHOR: message_row
/** One message, or one collapsed thread drawn from its newest message. */
export function MessageRow(props: MessageRowProps) {
  const { message, unread, selected, focusable, now, onSelect, onOpen } = props;
  return (
    <div
      role="option"
      aria-selected={selected}
      data-message-id={message.id}
      data-unread={unread || undefined}
      tabIndex={focusable ? 0 : -1}
      onClick={(event: MouseEvent) => {
        if (event.ctrlKey || event.metaKey) onOpen?.(true);
        else onSelect?.();
      }}
      onDoubleClick={() => onOpen?.(false)}
      onKeyDown={rowKeys(onSelect, onOpen)}
      className={cn(
        "flex h-(--row-height) shrink-0 cursor-default items-center gap-3 rounded-sm px-4 text-sm text-text-secondary outline-none select-none hover:bg-surface-hover focus-visible:ring-2 focus-visible:ring-focus-ring",
        unread && "text-text-primary",
        selected && "bg-surface-selected hover:bg-surface-selected",
      )}
    >
      <span className="flex size-4 shrink-0 items-center justify-center">
        <UnreadDot unread={unread} />
      </span>
      <SenderCell {...props} />
      <SubjectCell message={message} />
      {message.has_attachments && (
        <Icon
          name="attachment"
          size="sm"
          className="shrink-0 text-text-muted"
          label="Has attachments"
        />
      )}
      <time
        dateTime={new Date(message.date).toISOString()}
        title={fullTime(message.date)}
        className="shrink-0 text-text-muted tabular-nums"
      >
        {relativeTime(message.date, now)}
      </time>
    </div>
  );
}
// ANCHOR_END: message_row

/** Space selects; Enter opens in a tab, Ctrl+Enter in the background. */
function rowKeys(onSelect: MessageRowProps["onSelect"], onOpen: MessageRowProps["onOpen"]) {
  return (event: KeyboardEvent) => {
    if (event.key === " ") {
      event.preventDefault();
      onSelect?.();
    } else if (event.key === "Enter") {
      event.preventDefault();
      onOpen?.(event.ctrlKey || event.metaKey);
    }
  };
}

/** The sender, bold when unread, then the thread's message count. */
function SenderCell({ message, unread, threadCount, threadToggle, indent }: MessageRowProps) {
  const sender = message.sender_name ?? message.sender ?? "(no sender)";
  const showCount = threadCount !== undefined && threadCount > 1;
  return (
    <span
      className={cn(
        "flex w-(--list-sender-width) max-w-2/5 shrink-0 items-center gap-1",
        unread && "font-semibold",
        indent && "ps-5",
      )}
    >
      <span className="truncate">{sender}</span>
      {showCount && <span className="shrink-0 font-normal text-text-muted">{threadCount}</span>}
      {threadToggle}
    </span>
  );
}

/**
 * The subject, then the snippet in muted text, cut off at the end of the line.
 * Unread rows darken it but keep it regular: only the sender turns bold.
 */
function SubjectCell({ message }: { message: MessageRowData }) {
  return (
    <span className="min-w-0 flex-1 truncate">
      <span>{message.subject ?? "(no subject)"}</span>
      {message.snippet && <span className="ms-2 text-text-muted">{message.snippet}</span>}
    </span>
  );
}
