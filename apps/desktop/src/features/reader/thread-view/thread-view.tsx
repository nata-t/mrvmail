// design-ref: thread-view, message-card | reader-split__default__light__01 (Notion Mail: the subject once over a divider, then each message as its own bordered, rounded card with a soft shadow, like its reply card); contact-card__side-panel__light__01 (Page 2's comment list: avatar, name, date per compact entry); older messages fold into a pill between two rules
import { useCallback, useState } from "react";

import type { ThreadDetail } from "@/shared/core-client";
import { Icon, Separator } from "@/shared/design-system";

import { MessageCard } from "../message-card/message-card";
import { MessageSubject } from "../message-header/message-header";
import { ReaderInsetProvider } from "../reader-inset";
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
  const count = thread.messages.length;
  return (
    <article
      aria-label={thread.subject ?? "Conversation"}
      className="flex h-full flex-col overflow-y-auto"
    >
      <MessageSubject
        subject={thread.subject}
        tags={[]}
        meta={count === 1 ? "1 message" : `${String(count)} messages`}
      />
      <Separator />
      <ReaderInsetProvider value="card">
        <ol aria-label="Messages" className="flex flex-col gap-3 px-8 pt-6 pb-10">
          {threadItems(thread.messages, expanded, unfolded).map((item) => (
            <li key={item.kind === "fold" ? `fold-${String(item.key)}` : item.message.id}>
              {item.kind === "fold" ? (
                <Fold
                  count={item.messages.length}
                  onOpen={() => {
                    setUnfolded((keys) => new Set(keys).add(item.key));
                  }}
                />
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
      </ReaderInsetProvider>
    </article>
  );
}

/** Older read messages folded away: a pill between two rules, which unfolds them. */
function Fold({ count, onOpen }: { count: number; onOpen: () => void }) {
  return (
    <button
      type="button"
      onClick={onOpen}
      className="group flex w-full items-center gap-3 py-1 text-xs text-text-muted outline-none"
    >
      <span className="h-px flex-1 bg-divider" />
      <span className="flex items-center gap-1 rounded-full border border-border-subtle bg-surface-base px-3 py-1 group-hover:border-border-strong group-hover:text-text-primary group-focus-visible:ring-2 group-focus-visible:ring-focus-ring">
        <Icon name="chevron-down" size="xs" />
        {foldLabel(count)}
      </span>
      <span className="h-px flex-1 bg-divider" />
    </button>
  );
}
