// design-ref: thread-view, message-card, empty-state | message-header__reader-open__light__01 and reader-split__selected__light__01 (header over the body column); empty-state (no-message-selected, U2 Notion Club "reviewing")
import { useState } from "react";

import { z } from "zod";

import { useSetting, type MessageRow } from "@/shared/core-client";
import { EmptyState } from "@/shared/design-system";

import { MessageCard } from "./message-card/message-card";
import { ThreadView } from "./thread-view/thread-view";

export interface ReaderProps {
  message: MessageRow | null;
  /** "Now", for the date; the moment the reader mounted when left out. */
  now?: number | undefined;
  /** Only this message, whatever `reading.conversation_view` says (a message tab). */
  single?: boolean;
}

/** Show the selected message's whole conversation (Thunderbird's conversation view). */
export const CONVERSATION_VIEW = "reading.conversation_view";
const conversationSchema = z.boolean();

// ANCHOR: reader
/**
 * The selected message. With `reading.conversation_view` on (the default)
 * it shows the message's conversation, opened at that message; otherwise,
 * or when `single`, the one message.
 */
export function Reader({ message, now, single = false }: ReaderProps) {
  const [conversation] = useSetting(CONVERSATION_VIEW, conversationSchema, true);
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
  if (conversation && !single && message.thread_id !== null) {
    return (
      <ThreadView
        key={message.id}
        threadId={message.thread_id}
        focusId={message.id}
        now={now ?? mountedAt}
      />
    );
  }
  return <OpenMessage key={message.id} message={message} now={now ?? mountedAt} />;
}
// ANCHOR_END: reader

function OpenMessage({ message, now }: { message: MessageRow; now: number }) {
  return (
    <article
      aria-label={message.subject ?? "Message"}
      className="flex h-full flex-col overflow-y-auto"
    >
      <MessageCard message={message} expanded showSubject now={now} />
    </article>
  );
}
