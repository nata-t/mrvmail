// design-ref: thread-view, message-header, attachment-chip, empty-state | message-header__reader-open__light__01 and reader-split__selected__light__01 (header over the body column); empty-state (no-message-selected, U2 Notion Club "reviewing")
import { useState } from "react";

import { useTransport, type MessageRow } from "@/shared/core-client";
import { EmptyState } from "@/shared/design-system";

import { AttachmentList } from "./attachment-list/attachment-list";
import { MessageBody } from "./message-body/message-body";
import { DetailsPopover } from "./message-header/details-popover";
import { headerFromRow } from "./message-header/header-from-row.logic";
import { MessageHeader } from "./message-header/message-header";
import { RemoteContentBanner } from "./remote-content-banner/remote-content-banner";
import { useMessageDetail } from "./use-message-detail";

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
  const transport = useTransport();
  const detail = useMessageDetail(message.id);
  // The row's own fields show at once; the full header replaces them.
  const header = detail.data?.header ?? headerFromRow(message);
  return (
    <article
      aria-label={message.subject ?? "Message"}
      className="flex h-full flex-col overflow-y-auto"
    >
      <MessageHeader
        header={header}
        now={now ?? mountedAt}
        details={<DetailsPopover header={header} />}
      />
      {detail.data && (
        <RemoteContentBanner
          remote={detail.data.remote}
          onAllow={(scope) => {
            void transport.allowRemoteContent(message.id, scope);
          }}
        />
      )}
      <MessageBody id={message.id} />
      {detail.data && (
        <AttachmentList
          messageId={message.id}
          attachments={detail.data.attachments}
          thumbnailUrl={(id) => transport.attachmentUrl(id)}
        />
      )}
    </article>
  );
}
