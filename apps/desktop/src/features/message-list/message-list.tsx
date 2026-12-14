// design-ref: inbox-list, empty-state, loading-state, error-state | inbox-list__default__light__01 and reader-split__selected__light__01 (rows on --background, no lines between rows, inset 12 from the pane edge); list-skeleton, empty-state (inbox-zero, U2), error-state
import { toCoreError, type ViewOptions, type ViewRow, type ViewSpec } from "@/shared/core-client";
import { EmptyState, ErrorState, ListSkeleton } from "@/shared/design-system";

import { useMessageView } from "./use-message-view";
import { useMessageWindow } from "./use-message-window";

export interface MessageListProps {
  /** Which messages to show; `null` while nothing is chosen. */
  spec: ViewSpec | null;
  options: ViewOptions;
}

// ANCHOR: message_list
/** The messages of a view, newest first by default, through the view contract. */
export function MessageList({ spec, options }: MessageListProps) {
  const handle = useMessageView(spec, options);
  const page = useMessageWindow(handle);
  if (spec === null) {
    return null;
  }
  if (page.isError) {
    const retry = () => {
      void page.refetch();
    };
    return (
      <ErrorState
        title="Messages didn't load"
        body={toCoreError(page.error).message}
        onRetry={retry}
      />
    );
  }
  if (!page.data) {
    return <ListSkeleton className="px-3" />;
  }
  if (page.data.total === 0) {
    return (
      <EmptyState moment="inbox-zero" title="Nothing here" body="This folder has no messages." />
    );
  }
  return (
    <div
      role="listbox"
      aria-label="Messages"
      className="flex h-full flex-col overflow-y-auto px-3 py-2"
    >
      {page.data.rows.map((row) => (
        <PlainRow key={rowKey(row)} row={row} />
      ))}
    </div>
  );
}
// ANCHOR_END: message_list

/** A stable React key for any row. */
export function rowKey(row: ViewRow): string {
  if (row.kind === "Message") return `m${String(row.id)}`;
  if (row.kind === "Thread") return `t${String(row.thread_id)}`;
  return `g${row.key}`;
}

/** Sender and subject on one line; the full row arrives in 3.4.2. */
function PlainRow({ row }: { row: ViewRow }) {
  const message = row.kind === "Thread" ? row.newest : row.kind === "Message" ? row : null;
  return (
    <div
      role="option"
      aria-selected={false}
      className="flex h-(--row-height) items-center gap-3 px-4 text-sm"
    >
      {message ? `${message.sender_name ?? message.sender ?? ""} ${message.subject ?? ""}` : null}
    </div>
  );
}
