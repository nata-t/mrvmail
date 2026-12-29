import type { AccountStatus, CoreEventPayload, FolderNodeDto } from "./bindings";
import { CoreRequestError } from "./core-error";
import { mockFolderRows } from "./mock-folder-fixtures";
import type { Transport } from "./transport";

type FolderCalls = Pick<Transport, "foldersTree" | "syncRefreshFolders" | "syncSetUserIdle">;

export interface MockFolderOptions {
  emit: (event: CoreEventPayload) => void;
  /** Accounts removed so far: their folders are gone with them. */
  removed: ReadonlySet<number>;
  /** Fixture overrides per account, for tests. */
  trees?: ReadonlyMap<number, FolderNodeDto[]>;
}

function later<T>(fn: () => T): Promise<T> {
  return Promise.resolve().then(fn);
}

/**
 * The folder tree per account from fixtures, and a "refresh" that plays the
 * supervisor's events: connecting, then online and a changed tree.
 */
export function folderCalls({ emit, removed, trees }: MockFolderOptions): FolderCalls {
  const status = (account: number, status: AccountStatus) => {
    emit({ kind: "AccountStatusChanged", account, status, error: null });
  };
  return {
    foldersTree: (accountId) =>
      later(() => {
        if (removed.has(accountId)) {
          throw new CoreRequestError({
            kind: "InvalidInput",
            message: `no account AccountId(${String(accountId)})`,
          });
        }
        return trees?.get(accountId) ?? mockFolderRows(accountId);
      }),
    syncRefreshFolders: (accountId) =>
      later(() => {
        status(accountId, "connecting");
        status(accountId, "online");
        emit({ kind: "FolderTreeChanged", account: accountId });
      }),
    // The demo has no prefetch job to pause.
    syncSetUserIdle: () => later(() => undefined),
  };
}
