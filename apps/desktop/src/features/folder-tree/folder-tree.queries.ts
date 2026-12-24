import { defineQueryKeys, registerInvalidation } from "@/shared/core-client";

export const folderKeys = defineQueryKeys("folders", {
  /** Every account's roots from `list_folders` (Local Folders and imports). */
  tree: () => [],
  /** One account's rows from `folders_tree`. */
  account: (accountId: number) => ["account", accountId],
  /** The account's settings, for `imap.use_subscription`. */
  subscription: (accountId: number) => ["subscription", accountId],
});

// ANCHOR: folder_tree_rules
// A refresh changed the account's folders: refetch that account's tree.
registerInvalidation("FolderTreeChanged", (event, queryClient) => {
  void queryClient.invalidateQueries({ queryKey: folderKeys.account(event.account) });
});

// ANCHOR: folder_counts_rule
// Counts live in the rows, so changed counts refetch every tree (the event
// names folders, not accounts).
registerInvalidation("FolderCountsChanged", (_event, queryClient) => {
  void queryClient.invalidateQueries({ queryKey: folderKeys.all });
});
// ANCHOR_END: folder_counts_rule
// ANCHOR_END: folder_tree_rules

// A new or removed account adds or drops its tree.
registerInvalidation("AccountsChanged", (_event, queryClient) => {
  void queryClient.invalidateQueries({ queryKey: folderKeys.all });
});
