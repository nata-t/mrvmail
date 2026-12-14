import { hasFlag, MessageFlag, type MessageRow, type ViewRow } from "@/shared/core-client";

export interface RowContent {
  message: MessageRow;
  unread: boolean;
  threadCount?: number;
}

/** What a list row draws for a view row; group headings are drawn apart (4.6). */
export function rowContent(row: ViewRow): RowContent | null {
  if (row.kind === "Message") {
    return { message: row, unread: !hasFlag(row.flags, MessageFlag.Read) };
  }
  if (row.kind === "Thread") {
    return { message: row.newest, unread: row.unread_count > 0, threadCount: row.message_count };
  }
  return null;
}
