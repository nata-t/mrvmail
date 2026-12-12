import type {
  FolderNode,
  ViewHandle,
  ViewOptions,
  ViewRow,
  ViewSpec,
  ViewWindow,
} from "../bindings";
import { CoreRequestError } from "../core-error";
import { hasFlag, MessageFlag } from "../mail-flags";
import { DEMO_ACCOUNTS, DEMO_FOLDERS, type DemoAccount } from "./demo-folders";
import { generateDemoMessages, type DemoMessage } from "./demo-mail.fixtures";
import { buildViewRows } from "./demo-view.logic";

/** Folders and views from the demo mailbox, behind the same calls Phase 4 serves. */
export interface DemoMailSource {
  listFolders(): FolderNode[];
  openView(spec: ViewSpec, options: ViewOptions): ViewHandle;
  viewWindow(handle: ViewHandle, offset: number, limit: number): ViewWindow;
  viewCount(handle: ViewHandle): number;
  closeView(handle: ViewHandle): void;
}

let sharedMessages: DemoMessage[] | undefined;

/** The default demo mailbox, generated once and shared (it is never mutated). */
export function demoMessages(): DemoMessage[] {
  sharedMessages ??= generateDemoMessages();
  return sharedMessages;
}

/** An account's root node id: the account's folders hang below it. */
export function accountRootId(account: DemoAccount): number {
  return account.id * 100;
}

type FolderCounts = Map<number, { total: number; unread: number }>;

function countFolders(messages: DemoMessage[]): FolderCounts {
  const counts: FolderCounts = new Map();
  for (const { folderId, row } of messages) {
    const count = counts.get(folderId) ?? { total: 0, unread: 0 };
    count.total += 1;
    count.unread += hasFlag(row.flags, MessageFlag.Read) ? 0 : 1;
    counts.set(folderId, count);
  }
  return counts;
}

/** The folders directly below `parentId` (null: the account's top level). */
function folderNodes(
  account: DemoAccount,
  parentId: number | null,
  counts: FolderCounts,
): FolderNode[] {
  const below = DEMO_FOLDERS.filter((f) => f.accountId === account.id && f.parentId === parentId);
  return below.map((folder) => ({
    id: folder.id,
    account_id: account.id,
    parent_id: folder.parentId ?? accountRootId(account),
    name: folder.name,
    flags: folder.flags,
    total_count: counts.get(folder.id)?.total ?? 0,
    unread_count: counts.get(folder.id)?.unread ?? 0,
    children: folderNodes(account, folder.id, counts),
  }));
}

function folderTree(messages: DemoMessage[]): FolderNode[] {
  const counts = countFolders(messages);
  return DEMO_ACCOUNTS.map((account) => ({
    id: accountRootId(account),
    account_id: account.id,
    parent_id: null,
    name: account.name,
    flags: 0,
    total_count: 0,
    unread_count: 0,
    children: folderNodes(account, null, counts),
  }));
}

function unknownView(handle: ViewHandle): CoreRequestError {
  return new CoreRequestError({
    kind: "InvalidInput",
    message: `view ${String(handle)} is not open`,
  });
}

export function createDemoMailSource(messages: DemoMessage[] = demoMessages()): DemoMailSource {
  const views = new Map<ViewHandle, ViewRow[]>();
  let lastHandle = 0;
  const rowsOf = (handle: ViewHandle): ViewRow[] => {
    const rows = views.get(handle);
    if (!rows) {
      throw unknownView(handle);
    }
    return rows;
  };
  return {
    listFolders: () => folderTree(messages),
    openView: (spec, options) => {
      lastHandle += 1;
      views.set(lastHandle, buildViewRows(messages, spec, options));
      return lastHandle;
    },
    viewWindow: (handle, offset, limit) => {
      const rows = rowsOf(handle);
      return { offset, rows: rows.slice(offset, offset + limit), total: rows.length };
    },
    viewCount: (handle) => rowsOf(handle).length,
    closeView: (handle) => {
      views.delete(handle);
    },
  };
}
