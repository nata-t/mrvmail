import { parseAddressList, type HeaderView, type MessageRow } from "@/shared/core-client";

/** What the list row already knows, shown until the message's detail loads. */
export function headerFromRow(row: MessageRow): HeaderView {
  const from = parseAddressList(row.sender);
  const named =
    from[0] && !from[0].name && row.sender_name ? [{ ...from[0], name: row.sender_name }] : from;
  return {
    subject: row.subject,
    from: named,
    reply_to: [],
    to: parseAddressList(row.recipients),
    cc: [],
    bcc: [],
    newsgroups: [],
    followup_to: [],
    references: [],
    content_base: null,
    tags: [],
    list_id: null,
    date: row.date,
    all_headers: false,
    sender: [],
    in_reply_to: [],
    message_id: null,
    user_agent: null,
    organization: null,
  };
}
