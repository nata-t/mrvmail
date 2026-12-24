import { useQueries, useQuery, type UseQueryResult } from "@tanstack/react-query";
import { useMemo } from "react";

import { useAccounts } from "@/features/account-setup";
import { useTransport, type AccountSummary } from "@/shared/core-client";

import { buildNestedTree, type BuildOptions } from "./folder-tree.logic";
import { folderKeys } from "./folder-tree.queries";
import type { FolderTreeNode } from "./folder-tree.types";

// ANCHOR: use_account_folders
/** One account's folders as a sorted tree, refetched on `FolderTreeChanged` and `FolderCountsChanged`. */
export function useAccountFolders(accountId: number, options: BuildOptions = {}) {
  const transport = useTransport();
  const showUnsubscribed = options.showUnsubscribed ?? false;
  return useQuery({
    queryKey: folderKeys.account(accountId),
    queryFn: () => transport.foldersTree(accountId),
    select: (rows) => buildNestedTree(rows, accountId, { showUnsubscribed }),
  });
}
// ANCHOR_END: use_account_folders

/** An account as the root of its tree: not a folder, so its id is the account id negated. */
export function accountRoot(account: AccountSummary, children: FolderTreeNode[]): FolderTreeNode {
  return {
    id: -account.id,
    account_id: account.id,
    parent_id: null,
    name: account.display_name,
    flags: 0,
    total_count: 0,
    unread_count: 0,
    selectable: false,
    subscribed: true,
    remote_path: null,
    sort_order: null,
    children,
  };
}

export interface FolderTrees {
  /** One root per account, in sidebar order, each with its folders. */
  data: FolderTreeNode[] | undefined;
  isPending: boolean;
  isError: boolean;
  error: unknown;
  refetch: () => void;
}

/** Every account's tree, for the sidebar and "Go to folder". */
export function useFolderTree(): FolderTrees {
  const transport = useTransport();
  const accounts = useAccounts();
  const list = useMemo(() => accounts.data ?? [], [accounts.data]);
  const showAll = useShowUnsubscribed(list);
  const trees = useQueries({
    queries: list.map((account, index) => ({
      queryKey: folderKeys.account(account.id),
      queryFn: () => transport.foldersTree(account.id),
      select: (rows: Awaited<ReturnType<typeof transport.foldersTree>>) =>
        buildNestedTree(rows, account.id, { showUnsubscribed: showAll[index] ?? false }),
    })),
  });
  return useMemo(() => combine(accounts, list, trees), [accounts, list, trees]);
}

// ANCHOR: show_unsubscribed
/**
 * Per account: whether unsubscribed folders show (`imap.use_subscription`
 * off, Thunderbird's "Show only subscribed folders" unticked). Read from
 * the account's settings; Local Folders has no setting and shows all.
 */
function useShowUnsubscribed(list: AccountSummary[]): boolean[] {
  const transport = useTransport();
  const details = useQueries({
    queries: list.map((account) => ({
      queryKey: folderKeys.subscription(account.id),
      queryFn: () => transport.accountDetails(account.id),
      enabled: account.kind !== "local",
    })),
  });
  return list.map((account, index) => {
    if (account.kind === "local") return true;
    return details[index]?.data?.settings["imap.use_subscription"] === false;
  });
}
// ANCHOR_END: show_unsubscribed

function combine(
  accounts: UseQueryResult<AccountSummary[]>,
  list: AccountSummary[],
  trees: UseQueryResult<FolderTreeNode[]>[],
): FolderTrees {
  const failed = trees.find((tree) => tree.isError);
  const pending = accounts.isPending || trees.some((tree) => tree.isPending);
  const refetch = () => {
    void accounts.refetch();
    for (const tree of trees) void tree.refetch();
  };
  if (accounts.isError) {
    return { data: undefined, isPending: false, isError: true, error: accounts.error, refetch };
  }
  if (failed) {
    return { data: undefined, isPending: false, isError: true, error: failed.error, refetch };
  }
  if (pending) {
    return { data: undefined, isPending: true, isError: false, error: null, refetch };
  }
  const data = list.map((account, index) => accountRoot(account, trees[index]?.data ?? []));
  return { data, isPending: false, isError: false, error: null, refetch };
}
