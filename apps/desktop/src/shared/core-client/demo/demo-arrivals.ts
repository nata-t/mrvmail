import type { ViewRow } from "../bindings";
import type { DemoMessage } from "./demo-mail.fixtures";

/** Work's Inbox in `DEMO_FOLDERS`: where the demo's new mail arrives. */
export const ARRIVAL_FOLDER = 105;

/** A new unread message with id `id`, dated `now` (ms). */
export function arrivingMessage(id: number, now: number): DemoMessage {
  return {
    folderId: ARRIVAL_FOLDER,
    row: {
      id,
      thread_id: null,
      date: now,
      sender: "ines.okafor@larkspur.example",
      sender_name: "Ines Okafor",
      recipients: "me@larkspur.example",
      subject: `New arrival ${String(id)}`,
      snippet: "Just landed: this one came in while the list was open.",
      flags: 0,
      has_attachments: false,
    },
  };
}

/** The message a row shows: its own, or a thread's newest; none for a heading. */
export function rowMessageId(row: ViewRow): number | null {
  if (row.kind === "Message") return row.id;
  if (row.kind === "Thread") return row.newest.id;
  return null;
}
