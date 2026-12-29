import type { AccountStatus, AccountSyncStatus, CoreEventPayload, FolderNodeDto } from "./bindings";
import { CoreRequestError } from "./core-error";
import { mockFolderRows } from "./mock-folder-fixtures";
import type { Transport } from "./transport";

type FolderCalls = Pick<
  Transport,
  "foldersTree" | "syncRefreshFolders" | "syncSetUserIdle" | "syncStatus" | "syncNow" | "syncNowAll"
>;

/** How the demo's sync status starts. */
export type SyncScript = "up_to_date" | "offline" | "error";

export interface MockFolderOptions {
  emit: (event: CoreEventPayload) => void;
  /** The first account's starting sync state (default up to date). */
  syncScript?: SyncScript;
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
export function folderCalls({ emit, removed, trees, syncScript }: MockFolderOptions): FolderCalls {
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
    syncStatus: () => later(() => demoStatuses(removed, syncScript ?? "up_to_date")),
    syncNow: (accountId) =>
      later(() => {
        playSync(emit, accountId);
      }),
    syncNowAll: () =>
      later(() => {
        for (const { account } of demoStatuses(removed, "up_to_date")) playSync(emit, account);
      }),
  };
}

/** The demo accounts, up to date a couple of minutes ago, unless scripted otherwise. */
function demoStatuses(removed: ReadonlySet<number>, script: SyncScript): AccountSyncStatus[] {
  const now = Math.floor(Date.now() / 1000);
  return [1, 2]
    .filter((account) => !removed.has(account))
    .map((account) => {
      const scripted = account === 1 && script !== "up_to_date";
      return {
        account,
        state: scripted && script === "offline" ? "offline" : "online",
        current: null,
        last_sync_at: now - 120 * account,
        last_error: scripted
          ? script === "offline"
            ? "network error: connection refused"
            : "the server said NO: [LIMIT] too many connections"
          : null,
      };
    });
}

/** "Sync now" in the demo: a short Inbox sync with progress, then online. */
function playSync(emit: (event: CoreEventPayload) => void, account: number): void {
  const progress = (done: number) => {
    emit({
      kind: "SyncProgress",
      progress: { account, folder: account * 100 + 1, stage: "headers", done, total: 50_000 },
    });
  };
  progress(12_400);
  progress(31_000);
  progress(50_000);
  emit({ kind: "AccountStatusChanged", account, status: "online", error: null });
  emit({ kind: "AccountConnection", account, state: { kind: "idle" } });
}
