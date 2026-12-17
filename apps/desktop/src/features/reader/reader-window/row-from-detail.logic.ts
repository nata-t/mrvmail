import { MessageFlag, type MessageDetail, type MessageRow } from "@/shared/core-client";

/** The `From` value as the list stores it: `Ana Lee <ana@x>`, or the bare address. */
function senderOf(detail: MessageDetail): string | null {
  const from = detail.header.from[0];
  if (!from) return null;
  return from.name ? `${from.name} <${from.address}>` : from.address;
}

// ANCHOR: row_from_detail
/**
 * A list row for a message known only by ID (a reader window): what the
 * reader needs to draw it. It isn't in a thread here, and it is shown, so
 * it counts as read.
 */
export function rowFromDetail(detail: MessageDetail): MessageRow {
  const { header } = detail;
  const recipients = header.to.map((a) => (a.name ? `${a.name} <${a.address}>` : a.address));
  return {
    id: detail.id,
    thread_id: null,
    date: header.date,
    sender: senderOf(detail),
    sender_name: header.from[0]?.name ?? header.from[0]?.address ?? null,
    recipients: recipients.length > 0 ? recipients.join(", ") : null,
    subject: header.subject,
    snippet: null,
    flags: MessageFlag.Read,
    has_attachments: detail.attachments.some((a) => !a.is_inline),
  };
}
// ANCHOR_END: row_from_detail
