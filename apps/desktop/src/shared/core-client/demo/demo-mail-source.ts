import type {
  FolderNode,
  MessageRow,
  ViewHandle,
  ViewOptions,
  ViewSpec,
  ViewWindow,
} from "../bindings";
import { hasFlag, MessageFlag } from "../mail-flags";
import { DEMO_ACCOUNTS, DEMO_FOLDERS, type DemoAccount } from "./demo-folders";
import { generateDemoMessages, type DemoMessage } from "./demo-mail.fixtures";
import { DemoViews } from "./demo-views";

/** Folders and views from the demo mailbox, behind the same calls Phase 4 serves. */
export interface DemoMailSource {
  listFolders(): FolderNode[];
  openView(spec: ViewSpec, options: ViewOptions): ViewHandle;
  updateView(handle: ViewHandle, options: ViewOptions): number;
  setThreadExpanded(handle: ViewHandle, thread: number, expanded: boolean): number;
  setAllThreadsExpanded(handle: ViewHandle, expanded: boolean): number;
  viewWindow(handle: ViewHandle, offset: number, limit: number): ViewWindow;
  viewCount(handle: ViewHandle): number;
  viewPosition(handle: ViewHandle, messageId: number): number | null;
  /** Files `message` as new mail; returns the open views it rebuilt. */
  deliver(message: DemoMessage): ViewHandle[];
  closeView(handle: ViewHandle): void;
  /** One message's row, or `undefined` if no message has that ID. */
  message(id: number): MessageRow | undefined;
  /** A conversation's messages, oldest first; empty if there is no such thread. */
  thread(id: number): MessageRow[];
  /** The folder a message is filed in, as the Details panel names it. */
  folderNames(id: number): string[];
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

export function createDemoMailSource(shared: DemoMessage[] = demoMessages()): DemoMailSource {
  // Delivered mail joins this copy; the shared demo mailbox stays as generated.
  const messages = [...shared];
  const views = new DemoViews(messages);
  const byId = new Map(messages.map((m) => [m.row.id, m.row]));
  return {
    listFolders: () => folderTree(messages),
    openView: (spec, options) => views.open(spec, options),
    updateView: (handle, options) => views.update(handle, options),
    setThreadExpanded: (handle, thread, expanded) =>
      views.setThreadExpanded(handle, thread, expanded),
    setAllThreadsExpanded: (handle, expanded) => views.setAllThreadsExpanded(handle, expanded),
    viewWindow: (handle, offset, limit) => views.window(handle, offset, limit),
    viewCount: (handle) => views.count(handle),
    viewPosition: (handle, messageId) => views.position(handle, messageId),
    deliver: (message) => {
      messages.push(message);
      byId.set(message.row.id, message.row);
      return views.rebuildAll();
    },
    closeView: (handle) => {
      views.close(handle);
    },
    message: (id) => byId.get(id),
    folderNames: (id) => {
      const folderId = messages.find((m) => m.row.id === id)?.folderId;
      const name = DEMO_FOLDERS.find((f) => f.id === folderId)?.name;
      return name ? [name] : [];
    },
    thread: (id) =>
      messages
        .map((m) => m.row)
        .filter((row) => row.thread_id === id)
        .sort((a, b) => a.date - b.date || a.id - b.id),
  };
}
