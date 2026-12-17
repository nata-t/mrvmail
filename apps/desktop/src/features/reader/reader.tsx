// design-ref: thread-view, message-card, empty-state | message-header__reader-open__light__01 and reader-split__selected__light__01 (header over the body column); empty-state (no-message-selected, U2 Notion Club "reviewing")
import { useState } from "react";

import type { MessageRow } from "@/shared/core-client";
import { EmptyState } from "@/shared/design-system";

import { MessageCard } from "./message-card/message-card";

export interface ReaderProps {
  message: MessageRow | null;
  /** "Now", for the date; the moment the reader mounted when left out. */
  now?: number | undefined;
}

// ANCHOR: reader
/** The selected message: its header, then its body in the sandboxed frame. */
export function Reader({ message, now }: ReaderProps) {
  if (!message) {
    return (
      <EmptyState
        moment="no-message-selected"
        title="No message selected"
        body="Pick a message in the list to read it here."
      />
    );
  }
  return <OpenMessage key={message.id} message={message} now={now} />;
}
// ANCHOR_END: reader

function OpenMessage({ message, now }: { message: MessageRow; now?: number | undefined }) {
  const [mountedAt] = useState(Date.now);
  return (
    <article
      aria-label={message.subject ?? "Message"}
      className="flex h-full flex-col overflow-y-auto"
    >
      <MessageCard message={message} expanded showSubject now={now ?? mountedAt} />
    </article>
  );
}
