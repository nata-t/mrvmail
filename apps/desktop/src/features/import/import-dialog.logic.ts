import type { FolderNode, JobId } from "@/shared/core-client";

/** Where the dialog is: choosing a source, watching a job, or showing why it failed. */
export type ImportPhase =
  | { step: "choose" }
  | {
      step: "running";
      jobId: JobId;
      done: number;
      total: number;
      before: number;
      /** Picked up at start-up after the app quit midway. */
      resumed: boolean;
    }
  | { step: "failed"; message: string };

/** How far along, 0 to 100. Progress is in bytes of the source files. */
export function percent(done: number, total: number): number {
  return total > 0 ? Math.min(100, (done / total) * 100) : 0;
}

const UNITS = ["B", "KB", "MB", "GB", "TB"] as const;

/** `1536` → `1.5 KB`; one decimal below 10, none above. */
export function formatBytes(bytes: number): string {
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const digits = unit > 0 && value < 10 ? 1 : 0;
  return `${value.toFixed(digits)} ${UNITS[unit] ?? "B"}`;
}

/** Messages in every folder, subfolders included. */
export function totalMessages(nodes: readonly FolderNode[]): number {
  return nodes.reduce((sum, node) => sum + node.total_count + totalMessages(node.children), 0);
}

function messages(count: number): string {
  return `${count.toLocaleString("en-US")} ${count === 1 ? "message" : "messages"}`;
}

/** The toast after an import ends; `count` is how many messages were added. */
export function finishedMessage(count: number, cancelled: boolean): string {
  if (cancelled) {
    return count > 0 ? `Import cancelled. Kept ${messages(count)}.` : "Import cancelled.";
  }
  return count > 0
    ? `Imported ${messages(count)} into Local Folders`
    : "No new messages: they were already in Local Folders";
}
