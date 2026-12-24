import type { AccountId, FolderNode, FolderNodeDto } from "@/shared/core-client";

/** A folder as the tree shows it: a `FolderNode` plus what the server said about opening it. */
export interface FolderTreeNode extends Omit<FolderNode, "children"> {
  /** False for a `\Noselect` level: shown, never opened. */
  selectable: boolean;
  subscribed: boolean;
  /** The server's name for it, as the copies settings store it. */
  remote_path: string | null;
  sort_order: number | null;
  children: FolderTreeNode[];
}

export type { AccountId, FolderNodeDto };
