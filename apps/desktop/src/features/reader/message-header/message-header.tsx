// design-ref: message-header, tooltip | message-header__reader-open__light__01 (subject over label pills, a divider, then sender name over a muted "To …" line, date right in --text-muted); U6 Page 2 comment header fig:Ml8zBe:1:174 (24px avatar, name, gap 8); U5 fig:Ml8zBe:1:132 (heading 24 semibold); label pills from LabelPill (md)
import type { ReactNode } from "react";

import type { EmailAddress, HeaderView } from "@/shared/core-client";
import {
  cn,
  LabelPill,
  SenderAvatar,
  Separator,
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@/shared/design-system";
import { fullTime, relativeTime } from "@/shared/format";

import { useReaderInset } from "../reader-inset";
import { summarizeRecipients } from "./recipients.logic";

export interface MessageHeaderProps {
  header: HeaderView;
  /** "Now", for the relative date. */
  now: number;
  /** The user's own addresses, which read "me". */
  mine?: string[];
  /** The details popover's trigger (5.4.3). */
  details?: ReactNode;
  /** Leave the subject to the thread above (a card in a conversation). */
  showSubject?: boolean;
}

// ANCHOR: message_header
/** Subject and labels, then who sent it to whom, and when. */
export function MessageHeader({
  header,
  now,
  mine,
  details,
  showSubject = true,
}: MessageHeaderProps) {
  const inset = useReaderInset();
  return (
    <>
      {showSubject && (
        <>
          <MessageSubject subject={header.subject} tags={header.tags} />
          <Separator />
        </>
      )}
      <div className={cn("flex items-start gap-2 text-sm", inset.px, inset.headerY)}>
        <SenderLine
          sender={header.from[0]}
          recipients={summarizeRecipients(header.to, header.cc, mine)}
        />
        <Tooltip>
          <TooltipTrigger asChild>
            <time
              dateTime={new Date(header.date).toISOString()}
              className="shrink-0 text-text-muted"
            >
              {relativeTime(header.date, now)}
            </time>
          </TooltipTrigger>
          <TooltipContent>{fullTime(header.date)}</TooltipContent>
        </Tooltip>
        {details}
      </div>
    </>
  );
}
// ANCHOR_END: message_header

/** The subject as the page's heading, with the message's labels under it. */
export function MessageSubject({
  subject,
  tags,
  meta,
}: {
  subject: string | null;
  tags: string[];
  /** A muted line under the subject, such as "11 messages". */
  meta?: string;
}) {
  return (
    <header className="px-14 pt-10 pb-4">
      <h1 className="text-xl font-semibold text-text-primary">{subject ?? "(no subject)"}</h1>
      {meta && <p className="mt-1 text-sm text-text-muted">{meta}</p>}
      {tags.length > 0 && (
        <ul aria-label="Labels" className="mt-3 flex flex-wrap gap-2">
          {tags.map((tag) => (
            <li key={tag}>
              <LabelPill size="md">{tag}</LabelPill>
            </li>
          ))}
        </ul>
      )}
    </header>
  );
}

function SenderLine({
  sender,
  recipients,
}: {
  sender: EmailAddress | undefined;
  recipients: string;
}) {
  return (
    <>
      {sender && (
        <SenderAvatar
          email={sender.address}
          {...(sender.name ? { name: sender.name } : {})}
          size="md"
        />
      )}
      <div className="min-w-0 flex-1">
        <p className="truncate">
          <span className="font-medium text-text-primary">
            {sender?.name ?? sender?.address ?? "(no sender)"}
          </span>
          {sender?.name && <span className="ml-2 text-text-muted">{sender.address}</span>}
        </p>
        {recipients && <p className="truncate text-text-muted">{recipients}</p>}
      </div>
    </>
  );
}
