// design-ref: thread-view, empty-state | reader-split__selected__light__01 (subject ≈ 24px on top, a --divider line, then sender and "To" in 14px with the date right in --text-muted); U5 fig:Ml8zBe:1:132 (heading 24 semibold); empty-state (no-message-selected, U2 Notion Club "reviewing")
import { useState } from "react";

import type { MessageRow } from "@/shared/core-client";
import { EmptyState, Separator } from "@/shared/design-system";
import { fullTime, relativeTime } from "@/shared/format";

import { MessageBody } from "./message-body/message-body";

export interface ReaderProps {
  message: MessageRow | null;
  /** "Now", for the date; the moment the reader mounted when left out. */
  now?: number | undefined;
}

// ANCHOR: reader
/** The selected message: its header, then its body in the sandboxed frame. */
export function Reader({ message, now }: ReaderProps) {
  const [mountedAt] = useState(Date.now);
  if (!message) {
    return (
      <EmptyState
        moment="no-message-selected"
        title="No message selected"
        body="Pick a message in the list to read it here."
      />
    );
  }
  return (
    <article
      aria-label={message.subject ?? "Message"}
      className="flex h-full flex-col overflow-y-auto"
    >
      <header className="px-14 pt-10 pb-4">
        <h1 className="text-xl font-semibold text-text-primary">
          {message.subject ?? "(no subject)"}
        </h1>
      </header>
      <Separator />
      <div className="flex items-start justify-between gap-4 px-14 py-6 text-sm">
        <div className="min-w-0">
          <p className="truncate text-text-primary">
            {message.sender_name ?? message.sender ?? "(no sender)"}
          </p>
          {message.recipients && (
            <p className="truncate text-text-muted">To {message.recipients}</p>
          )}
        </div>
        <time
          dateTime={new Date(message.date).toISOString()}
          title={fullTime(message.date)}
          className="shrink-0 text-text-muted"
        >
          {relativeTime(message.date, now ?? mountedAt)}
        </time>
      </div>
      <MessageBody id={message.id} />
    </article>
  );
}
// ANCHOR_END: reader
