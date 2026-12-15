import { createMockTransport, type MessageRow, type MockTransport } from "@/shared/core-client";

/** The synthetic view's size: 200k rows, the size of a large real folder. */
export const PERF_ROWS = 200_000;

const SENDERS = ["Astrid Berg", "Mira Okafor", "Kofi Mensah", "Lena Novak", "Tidepool Billing"];
const SUBJECTS = [
  "Contract renewal for next year",
  "Re: Ideas for the offsite",
  "Weekly report",
  "Photos from the trip",
  "Re: Re: Lunch on Friday?",
];
const NEWEST = Date.UTC(2026, 11, 1);

// ANCHOR: perf_message
/**
 * Message `index` of the synthetic view, the same every time: a mix of unread
 * rows, attachments and snippets, newest first, an hour apart.
 */
export function perfMessage(index: number): MessageRow {
  return {
    id: index + 1,
    thread_id: null,
    date: NEWEST - index * 3_600_000,
    sender: null,
    sender_name: SENDERS[index % SENDERS.length] ?? null,
    recipients: null,
    subject: `${SUBJECTS[index % SUBJECTS.length] ?? ""} #${String(index + 1)}`,
    snippet: index % 2 === 0 ? "A short preview of the first lines of the message" : null,
    flags: index % 3 === 0 ? 0 : 1,
    has_attachments: index % 7 === 0,
  };
}
// ANCHOR_END: perf_message

/**
 * A transport whose one view holds {@link PERF_ROWS} synthetic messages, for
 * measuring the list without a core. Windows are generated on request.
 */
export function createPerfTransport(total = PERF_ROWS): MockTransport {
  const transport = createMockTransport();
  const rows = (offset: number, limit: number) =>
    Array.from({ length: Math.max(0, Math.min(limit, total - offset)) }, (_, i) => ({
      kind: "Message" as const,
      ...perfMessage(offset + i),
    }));
  return {
    ...transport,
    openView: () => Promise.resolve(1),
    viewCount: () => Promise.resolve(total),
    viewWindow: (_handle, offset, limit) =>
      Promise.resolve({ offset, total, rows: rows(offset, limit) }),
  };
}
