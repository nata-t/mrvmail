import type { DeleteModel } from "@/shared/core-client";

import type { Option } from "../setting-controls/setting-controls";

/** "Check for new messages every" choices; a stored value not listed is added. */
export function minuteOptions(current: number): Option<string>[] {
  const minutes = [1, 5, 10, 15, 30, 60];
  const listed = minutes.includes(current) ? minutes : [...minutes, current].sort((a, b) => a - b);
  return listed.map((n) => ({
    value: String(n),
    label: n === 1 ? "1 minute" : `${String(n)} minutes`,
  }));
}

/** "Maximum number of server connections to cache" (`am-server-advanced.xhtml`). */
export function connectionOptions(current: number): Option<string>[] {
  const counts = [1, 2, 3, 4, 5, 8, 10];
  const listed = counts.includes(current) ? counts : [...counts, current].sort((a, b) => a - b);
  return listed.map((n) => ({ value: String(n), label: String(n) }));
}

/** "When I delete a message" (`am-server.xhtml` `imap.deleteModel`). */
export const DELETE_OPTIONS: readonly Option<DeleteModel>[] = [
  { value: "move_to_trash", label: "Move it to the Trash folder" },
  { value: "mark_deleted", label: "Just mark it as deleted" },
  { value: "delete_immediately", label: "Remove it immediately" },
];
