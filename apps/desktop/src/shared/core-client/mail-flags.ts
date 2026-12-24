/** `nsMsgFolderFlags` bits the UI reads (`TB/mailnews/base/public/nsMsgFolderFlags.idl`). */
export const FolderFlag = {
  Virtual: 0x20,
  Trash: 0x100,
  SentMail: 0x200,
  Drafts: 0x400,
  Queue: 0x800,
  Inbox: 0x1000,
  Archive: 0x4000,
  AllMail: 0x8000,
  Templates: 0x400000,
  /** `ImapNoselect`: a level the server lists but nobody can open. */
  ImapNoselect: 0x01000000,
  Junk: 0x40000000,
} as const;

/** `nsMsgMessageFlags` bits the UI reads (`TB/mailnews/base/public/nsMsgMessageFlags.idl`). */
export const MessageFlag = {
  Read: 0x1,
  Replied: 0x2,
  Marked: 0x4,
} as const;

export function hasFlag(flags: number, flag: number): boolean {
  return (flags & flag) !== 0;
}
