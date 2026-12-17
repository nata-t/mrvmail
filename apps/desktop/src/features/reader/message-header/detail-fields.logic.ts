import type { EmailAddress, HeaderView } from "@/shared/core-client";

/** One row of the details popover: addresses, or lines of text. */
export type DetailField =
  | { label: string; kind: "addresses"; addresses: EmailAddress[] }
  | { label: string; kind: "text"; lines: string[] };

const addresses = (label: string, list: EmailAddress[]): DetailField[] =>
  list.length > 0 ? [{ label, kind: "addresses", addresses: list }] : [];

const text = (label: string, lines: (string | null)[]): DetailField[] => {
  const kept = lines.filter((line): line is string => Boolean(line));
  return kept.length > 0 ? [{ label, kind: "text", lines: kept }] : [];
};

// ANCHOR: detail_fields
/**
 * Every header field the message has, in `gExpandedHeaderList`'s order,
 * empty ones left out. The hidden group follows when the core filled it
 * (`reading.show_all_headers`). `date` is already formatted.
 */
export function detailFields(header: HeaderView, date: string): DetailField[] {
  return [
    ...addresses("From", header.from),
    ...addresses("Reply-To", header.reply_to),
    ...addresses("To", header.to),
    ...addresses("Cc", header.cc),
    ...addresses("Bcc", header.bcc),
    ...text("Date", [date]),
    ...text("Newsgroups", header.newsgroups),
    ...text("Follow-up to", header.followup_to),
    ...text("Tags", header.tags),
    ...text("List", [header.list_id]),
    ...text("Content base", [header.content_base]),
    ...text(
      "References",
      header.references.map((id) => `<${id}>`),
    ),
    ...addresses("Sender", header.sender),
    ...text(
      "In reply to",
      header.in_reply_to.map((id) => `<${id}>`),
    ),
    ...text("Message-ID", [header.message_id ? `<${header.message_id}>` : null]),
    ...text("User agent", [header.user_agent]),
    ...text("Organization", [header.organization]),
  ];
}
// ANCHOR_END: detail_fields
