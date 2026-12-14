import { FolderFlag, hasFlag } from "@/shared/core-client";
import type { IconName } from "@/shared/design-system";

/** inbox-list__default__light__01 sidebar: Inbox, Sent, Drafts, Spam and Trash icons. */
const SPECIAL_ICONS: readonly (readonly [number, IconName])[] = [
  [FolderFlag.Inbox, "inbox"],
  [FolderFlag.Drafts, "drafts"],
  [FolderFlag.Templates, "file"],
  [FolderFlag.SentMail, "sent"],
  [FolderFlag.Archive, "archive"],
  [FolderFlag.Junk, "spam"],
  [FolderFlag.Trash, "trash"],
  [FolderFlag.Virtual, "views"],
  [FolderFlag.Queue, "upload"],
];

/** The icon for a folder, chosen by its special flag. */
export function folderIcon(flags: number): IconName {
  return SPECIAL_ICONS.find(([flag]) => hasFlag(flags, flag))?.[1] ?? "folder";
}
