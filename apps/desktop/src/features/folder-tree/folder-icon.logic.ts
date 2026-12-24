import { FolderFlag, hasFlag } from "@/shared/core-client";
import type { IconName } from "@/shared/design-system";

// ANCHOR: folder_icon
/**
 * The icon a folder's role gives it (`getFolderIcon` in `FolderUtils.sys.mjs`,
 * drawn from U1 Notion Icons; inbox-list__default__light__01 shows Inbox,
 * Sent, Drafts, Spam and Trash). The first matching flag wins; All Mail
 * comes before Archive because Gmail's All Mail carries both.
 */
const ROLE_ICONS: readonly (readonly [number, IconName])[] = [
  [FolderFlag.Inbox, "inbox"],
  [FolderFlag.Drafts, "drafts"],
  [FolderFlag.Templates, "file"],
  [FolderFlag.SentMail, "sent"],
  [FolderFlag.AllMail, "all-mail"],
  [FolderFlag.Archive, "archive"],
  [FolderFlag.Junk, "spam"],
  [FolderFlag.Trash, "trash"],
  [FolderFlag.Virtual, "views"],
  [FolderFlag.Queue, "upload"],
];

/** The icon for a folder, chosen by its special flag; plain folders get `folder`. */
export function folderIcon(flags: number): IconName {
  return ROLE_ICONS.find(([flag]) => hasFlag(flags, flag))?.[1] ?? "folder";
}
// ANCHOR_END: folder_icon
