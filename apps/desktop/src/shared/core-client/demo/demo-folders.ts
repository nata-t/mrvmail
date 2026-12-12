import { FolderFlag } from "../mail-flags";

/** A demo account: becomes the root node of its folder tree. */
export interface DemoAccount {
  id: number;
  name: string;
  email: string;
}

export interface DemoFolder {
  id: number;
  accountId: number;
  parentId: number | null;
  name: string;
  flags: number;
  /** Share of the 2,000 demo messages that land here. */
  weight: number;
}

export const DEMO_ACCOUNTS: readonly DemoAccount[] = [
  { id: 1, name: "Work", email: "me@larkspur.example" },
  { id: 2, name: "Personal", email: "me@meadow.example" },
];

const { Inbox, Drafts, Templates, SentMail, Archive, Junk, Trash, Queue } = FolderFlag;

/** 14 folders. Listed out of order on purpose: the folder tree sorts them. */
export const DEMO_FOLDERS: readonly DemoFolder[] = [
  { id: 101, accountId: 1, parentId: null, name: "Projects", flags: 0, weight: 4 },
  { id: 102, accountId: 1, parentId: 101, name: "Launch", flags: 0, weight: 3 },
  { id: 103, accountId: 1, parentId: null, name: "Trash", flags: Trash, weight: 3 },
  { id: 104, accountId: 1, parentId: null, name: "Sent", flags: SentMail, weight: 7 },
  { id: 105, accountId: 1, parentId: null, name: "Inbox", flags: Inbox, weight: 40 },
  { id: 106, accountId: 1, parentId: null, name: "Archives", flags: Archive, weight: 12 },
  { id: 107, accountId: 1, parentId: null, name: "Junk", flags: Junk, weight: 2 },
  { id: 108, accountId: 1, parentId: null, name: "Drafts", flags: Drafts, weight: 1 },
  { id: 201, accountId: 2, parentId: null, name: "Inbox", flags: Inbox, weight: 22 },
  { id: 202, accountId: 2, parentId: null, name: "Sent", flags: SentMail, weight: 3 },
  { id: 203, accountId: 2, parentId: null, name: "Templates", flags: Templates, weight: 0.5 },
  { id: 204, accountId: 2, parentId: null, name: "Drafts", flags: Drafts, weight: 0.5 },
  { id: 205, accountId: 2, parentId: null, name: "Unsent Messages", flags: Queue, weight: 0 },
  { id: 206, accountId: 2, parentId: null, name: "Trash", flags: Trash, weight: 2 },
];
