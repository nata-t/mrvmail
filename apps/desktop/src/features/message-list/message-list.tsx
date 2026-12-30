// design-ref: inbox-list, empty-state, loading-state, error-state | inbox-list__default__light__01 and reader-split__selected__light__01 (rows on --background, no lines between rows, inset 12 from the pane edge); list-skeleton, empty-state (inbox-zero and importing, U2), error-state
import { useState } from "react";

import {
  toCoreError,
  type MessageRow,
  type ViewOptions,
  type ViewSpec,
} from "@/shared/core-client";
import { EmptyState, ErrorState, ListSkeleton } from "@/shared/design-system";

import { MessageRows, type MessageOpener } from "./message-rows";
import { useMessageView } from "./use-message-view";
import { useMessageWindow } from "./use-message-window";
import { useFirstRowsMark } from "./use-first-rows-mark";
import { useThreadExpansion } from "./use-thread-expansion";

export interface MessageListProps {
  /** Which messages to show; `null` while nothing is chosen. */
  spec: ViewSpec | null;
  options: ViewOptions;
  selectedId: number | null;
  onSelect: (message: MessageRow) => void;
  onOpen?: MessageOpener | undefined;
  active?: boolean | undefined;
  /** What the server says the folder holds, when it is a synced folder. */
  remoteTotal?: number | undefined;
}

// ANCHOR: message_list
/** The messages of a view, newest first by default, fetched by page as the list scrolls. */
export function MessageList({
  spec,
  options,
  selectedId,
  onSelect,
  onOpen,
  active,
  remoteTotal,
}: MessageListProps) {
  const handle = useMessageView(spec, options);
  const page = useMessageWindow(handle);
  const threads = useThreadExpansion(handle);
  useFirstRowsMark(handle, page.loaded.length > 0);
  const [now] = useState(Date.now);
  if (spec === null) {
    return null;
  }
  if (page.error) {
    return (
      <ErrorState
        title="Messages didn't load"
        body={toCoreError(page.error).message}
        onRetry={page.refetch}
      />
    );
  }
  if (page.total === undefined) {
    return <ListSkeleton className="px-3" />;
  }
  if (page.total === 0) {
    return <EmptyFolder remoteTotal={remoteTotal ?? 0} />;
  }
  return (
    <MessageRows
      total={page.total}
      rowAt={page.rowAt}
      loaded={page.loaded}
      handle={handle ?? undefined}
      settled={page.settled}
      onRange={page.setRange}
      view={options}
      onToggleThread={threads.toggle}
      onSetAllThreads={threads.setAll}
      selectedId={selectedId}
      onSelect={onSelect}
      onOpen={onOpen}
      active={active}
      now={now}
    />
  );
}
// ANCHOR_END: message_list

/**
 * Nothing local: either the folder is empty, or the server has messages
 * that message sync (Phase 9) hasn't downloaded yet.
 */
function EmptyFolder({ remoteTotal }: { remoteTotal: number }) {
  if (remoteTotal === 0) {
    return (
      <EmptyState moment="inbox-zero" title="Nothing here" body="This folder has no messages." />
    );
  }
  const count = remoteTotal === 1 ? "1 message" : `${String(remoteTotal)} messages`;
  return (
    <EmptyState
      moment="importing"
      title="Messages for this folder haven't been downloaded yet"
      body={`The server holds ${count} here. They appear once message sync starts.`}
    />
  );
}
