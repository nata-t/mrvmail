import type { FolderNodeDto } from "./bindings";
import { FolderFlag } from "./mail-flags";

const { Inbox, Drafts, Templates, SentMail, Archive, AllMail, Junk, Trash, Queue } = FolderFlag;
const NOSELECT = FolderFlag.ImapNoselect;

interface Row {
  id: number;
  parent: number | null;
  name: string;
  /** The server path; defaults to the name (top level) or `parent/name`. */
  path?: string;
  flags?: number;
  subscribed?: boolean;
  unread?: number;
  total?: number;
}

function rows(list: Row[]): FolderNodeDto[] {
  const pathOf = (row: Row): string => {
    const parent = list.find((other) => other.id === row.parent);
    return row.path ?? (parent ? `${pathOf(parent)}/${row.name}` : row.name);
  };
  return list.map((row, index) => ({
    id: row.id,
    parent_id: row.parent,
    name: row.name,
    remote_path: pathOf(row),
    flags: row.flags ?? 0,
    total: row.total ?? 0,
    unread: row.unread ?? 0,
    subscribed: row.subscribed ?? true,
    selectable: ((row.flags ?? 0) & NOSELECT) === 0,
    sort_order: index,
  }));
}

/**
 * A Dovecot-like tree for the demo "Work" account (ids match the demo
 * mailbox's folders, so the views open): special folders, a nested
 * `Projects/Launch`, a non-ASCII name and an unsubscribed folder.
 */
export const DOVECOT_TREE: readonly FolderNodeDto[] = rows([
  { id: 105, parent: null, name: "Inbox", path: "INBOX", flags: Inbox, total: 812, unread: 14 },
  { id: 108, parent: null, name: "Drafts", flags: Drafts, total: 3 },
  { id: 104, parent: null, name: "Sent", flags: SentMail, total: 140 },
  { id: 106, parent: null, name: "Archives", flags: Archive, total: 240 },
  { id: 107, parent: null, name: "Junk", flags: Junk, total: 40, unread: 40 },
  { id: 103, parent: null, name: "Trash", flags: Trash, total: 61 },
  { id: 110, parent: null, name: "Café", total: 2 },
  { id: 101, parent: null, name: "Projects", total: 80, unread: 3 },
  { id: 102, parent: 101, name: "Launch", total: 60, unread: 1 },
  { id: 109, parent: null, name: "Unsubscribed", subscribed: false, total: 5 },
]);

/**
 * A Gmail-like tree for the demo "Personal" account: Inbox first, then the
 * `[Gmail]` level that can't be opened, with All Mail, Sent Mail, Spam and
 * Trash recognized by their roles.
 */
export const GMAIL_TREE: readonly FolderNodeDto[] = rows([
  { id: 201, parent: null, name: "Inbox", path: "INBOX", flags: Inbox, total: 440, unread: 9 },
  { id: 210, parent: null, name: "[Gmail]", flags: NOSELECT },
  { id: 211, parent: 210, name: "All Mail", flags: Archive | AllMail, total: 1200 },
  { id: 204, parent: 210, name: "Drafts", flags: Drafts, total: 1 },
  { id: 202, parent: 210, name: "Sent Mail", flags: SentMail, total: 60 },
  { id: 212, parent: 210, name: "Spam", flags: Junk, total: 12, unread: 12 },
  { id: 206, parent: 210, name: "Trash", flags: Trash, total: 4 },
  { id: 203, parent: null, name: "Templates", flags: Templates, total: 1 },
  { id: 205, parent: null, name: "Unsent Messages", flags: Queue },
]);

/** The fixture tree of a demo account; other accounts have only an Inbox. */
export function mockFolderRows(accountId: number): FolderNodeDto[] {
  if (accountId === 1) return [...DOVECOT_TREE];
  if (accountId === 2) return [...GMAIL_TREE];
  return rows([{ id: accountId * 100 + 1, parent: null, name: "Inbox", flags: Inbox }]);
}
