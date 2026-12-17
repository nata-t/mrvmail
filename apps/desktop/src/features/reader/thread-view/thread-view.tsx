// design-ref: thread-view, message-card | reader-split__default__light__01 and reader-split__selected__light__01 (the subject once as the page heading over a divider, then each message); thread-view__document__light__01 (Notion page rhythm); fold as a muted text row like Page 1's "Load more"
import { useCallback, useState } from "react";

import type { ThreadDetail } from "@/shared/core-client";
import { Icon, Separator } from "@/shared/design-system";

import { MessageCard } from "../message-card/message-card";
import { MessageSubject } from "../message-header/message-header";
import { foldLabel, initialExpanded, threadItems } from "./thread-view.logic";
import { useThreadDetail } from "./use-thread-detail";

export interface ThreadViewProps {
  threadId: number;
  /** The message picked in the list: open, and scrolled to. */
  focusId: number;
  now: number;
}

// ANCHOR: thread_view
/** A conversation as a stack of cards under its subject, oldest first. */
export function ThreadView({ threadId, focusId, now }: ThreadViewProps) {
  const thread = useThreadDetail(threadId);
  if (!thread.data) return null;
  return <ThreadCards key={threadId} thread={thread.data} focusId={focusId} now={now} />;
}
// ANCHOR_END: thread_view

function ThreadCards({
  thread,
  focusId,
  now,
}: {
  thread: ThreadDetail;
  focusId: number;
  now: number;
}) {
  const [expanded, setExpanded] = useState(() => initialExpanded(thread.messages, focusId));
  const [initialFocus] = useState(focusId);
  // Picking another message of the same conversation opens its card in place.
  const [shownFocus, setShownFocus] = useState(focusId);
  if (focusId !== shownFocus) {
    setShownFocus(focusId);
    setExpanded((open) => new Set(open).add(focusId));
  }
  const [unfolded, setUnfolded] = useState<ReadonlySet<number>>(new Set());
  // On opening, the picked message's body loads alone (B6); the others wait
  // for it, then load as they come near the screen.
  const [firstRendered, setFirstRendered] = useState(
    () => !thread.messages.some((m) => m.id === focusId),
  );
  const bodyReady = useCallback(
    (id: number) => {
      if (id === initialFocus) setFirstRendered(true);
    },
    [initialFocus],
  );
  const toggle = useCallback((id: number) => {
    setExpanded((open) => {
      const next = new Set(open);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  }, []);
  return (
    <article
      aria-label={thread.subject ?? "Conversation"}
      className="flex h-full flex-col overflow-y-auto"
    >
      <MessageSubject subject={thread.subject} tags={[]} />
      <Separator />
      <ol aria-label="Messages" className="flex flex-col">
        {threadItems(thread.messages, expanded, unfolded).map((item) => (
          <li
            key={item.kind === "fold" ? `fold-${String(item.key)}` : item.message.id}
            className="border-b border-divider last:border-b-0"
          >
            {item.kind === "fold" ? (
              <button
                type="button"
                onClick={() => {
                  setUnfolded((keys) => new Set(keys).add(item.key));
                }}
                className="flex w-full items-center gap-2 px-14 py-2 text-left text-sm text-text-muted outline-none hover:bg-surface-hover hover:text-text-primary focus-visible:ring-2 focus-visible:ring-focus-ring focus-visible:ring-inset"
              >
                <Icon name="chevron-down" size="sm" />
                {foldLabel(item.messages.length)}
              </button>
            ) : (
              <MessageCard
                message={item.message}
                expanded={item.expanded}
                now={now}
                focused={item.message.id === focusId}
                holdBody={item.message.id !== initialFocus && !firstRendered}
                lazyBody={item.message.id !== focusId}
                onBodyReady={bodyReady}
                onToggle={toggle}
              />
            )}
          </li>
        ))}
      </ol>
    </article>
  );
}
