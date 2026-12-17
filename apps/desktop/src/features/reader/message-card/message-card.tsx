// design-ref: message-card, message-header | reader-split__default__light__01 (Notion Mail conversation: sender row with avatar, name and date over the body; cards divided by a light rule); TB thread-card.mjs (a compact card shows sender, text and date); message-header__reader-open__light__01 for the open card's header
import { memo } from "react";

import {
  hasFlag,
  MessageFlag,
  useTransport,
  type MessageDetail,
  type MessageRow,
} from "@/shared/core-client";
import { cn, IconButton, SenderAvatar } from "@/shared/design-system";
import { relativeTime } from "@/shared/format";

import { AttachmentList } from "../attachment-list/attachment-list";
import { MessageBody } from "../message-body/message-body";
import { DetailsPopover } from "../message-header/details-popover";
import { headerFromRow } from "../message-header/header-from-row.logic";
import { MessageHeader } from "../message-header/message-header";
import { RemoteContentBanner } from "../remote-content-banner/remote-content-banner";
import { useInCard } from "../reader-inset";
import { useMessageDetail } from "../use-message-detail";
import { useFocusedCard } from "./use-focused-card";

export interface MessageCardProps {
  message: MessageRow;
  expanded: boolean;
  /** "Now", for dates. */
  now: number;
  /** Opens or closes the card with this message's id (Enter on its button); without it the card stays open. */
  onToggle?: ((id: number) => void) | undefined;
  /** Show the subject over the header (a single message has no thread heading). */
  showSubject?: boolean;
  /** Scroll this card into view when it mounts: the message picked in the list. */
  focused?: boolean;
  /** Keep the body waiting (another card's body loads first). */
  holdBody?: boolean;
  /** Load the body only near the screen. */
  lazyBody?: boolean;
  /** This message's body is on screen. */
  onBodyReady?: ((id: number) => void) | undefined;
}

// ANCHOR: message_card
/**
 * One message of a conversation: a one-line summary, or its header, body and
 * attachments. Memoized: moving the selection in a conversation re-renders
 * only the cards it touches (B6).
 */
export const MessageCard = memo(function MessageCard(props: MessageCardProps) {
  return props.expanded ? <OpenCard {...props} /> : <ClosedCard {...props} />;
});
// ANCHOR_END: message_card

function ClosedCard({ message, now, onToggle }: MessageCardProps) {
  const unread = !hasFlag(message.flags, MessageFlag.Read);
  const name = message.sender_name ?? message.sender ?? "(no sender)";
  return (
    <button
      type="button"
      aria-expanded={false}
      onClick={() => onToggle?.(message.id)}
      className="flex w-full items-center gap-3 rounded-lg border border-border-subtle bg-surface-base px-4 py-3 text-left text-sm outline-none hover:bg-surface-hover focus-visible:ring-2 focus-visible:ring-focus-ring"
    >
      <SenderAvatar email={message.sender ?? ""} name={name} size="sm" />
      <span
        className={`w-40 shrink-0 truncate text-text-primary ${unread ? "font-semibold" : "font-medium"}`}
      >
        {name}
      </span>
      <span className="min-w-0 flex-1 truncate text-text-muted">{message.snippet ?? ""}</span>
      <time dateTime={new Date(message.date).toISOString()} className="shrink-0 text-text-muted">
        {relativeTime(message.date, now)}
      </time>
    </button>
  );
}

function OpenCard(props: MessageCardProps) {
  const { message, now, onToggle, showSubject = false, focused } = props;
  // A card behind the picked one asks the core only once that one is on screen.
  const detail = useMessageDetail(message.id, props.holdBody !== true);
  const { ref, onBodyReady } = useFocusedCard(focused === true, message.id);
  // The row's own fields show at once; the full header replaces them.
  const header = detail.data?.header ?? headerFromRow(message);
  const name = message.sender_name ?? message.sender ?? "(no sender)";
  // In a conversation each message is a card; the picked one stands out.
  const card = useInCard()
    ? cn(
        "scroll-mt-4 overflow-hidden rounded-lg border bg-surface-base",
        focused ? "border-border-strong shadow-popover" : "border-border-subtle",
      )
    : undefined;
  return (
    <section ref={ref} aria-label={`Message from ${name}`} className={card}>
      <MessageHeader
        header={header}
        now={now}
        showSubject={showSubject}
        details={
          <>
            <DetailsPopover header={header} />
            {onToggle && (
              <IconButton
                icon="chevron-up"
                label="Collapse message"
                size="xs"
                onClick={() => {
                  onToggle(message.id);
                }}
              />
            )}
          </>
        }
      />
      <OpenCardContent
        id={message.id}
        detail={detail.data}
        hold={props.holdBody}
        lazy={props.lazyBody}
        onReady={() => {
          onBodyReady();
          props.onBodyReady?.(message.id);
        }}
      />
    </section>
  );
}

interface OpenCardContentProps {
  id: number;
  detail: MessageDetail | undefined;
  hold: boolean | undefined;
  lazy: boolean | undefined;
  onReady: () => void;
}

/**
 * The banner, the body in its frame, and the attachments. The frame keeps
 * its place while the detail loads, so it never reloads.
 */
function OpenCardContent({ id, detail, hold, lazy, onReady }: OpenCardContentProps) {
  const transport = useTransport();
  return (
    <>
      {detail && (
        <RemoteContentBanner
          remote={detail.remote}
          onAllow={(scope) => {
            void transport.allowRemoteContent(id, scope);
          }}
        />
      )}
      <MessageBody id={id} onReady={onReady} hold={hold} lazy={lazy} />
      {detail && (
        <AttachmentList
          messageId={id}
          attachments={detail.attachments}
          thumbnailUrl={(attachment) => transport.attachmentUrl(attachment)}
        />
      )}
    </>
  );
}
