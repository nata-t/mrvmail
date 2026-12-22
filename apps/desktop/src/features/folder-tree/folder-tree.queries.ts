import { defineQueryKeys, registerInvalidation } from "@/shared/core-client";

export const folderKeys = defineQueryKeys("folders", {
  tree: () => [],
});

// ANCHOR: folder_counts_rule
// Counts live in the tree, so changed counts refetch it (live from Phase 4.6).
registerInvalidation("FolderCountsChanged", (_event, queryClient) => {
  void queryClient.invalidateQueries({ queryKey: folderKeys.all });
});
// ANCHOR_END: folder_counts_rule

// A new or removed account adds or drops its root in the tree.
registerInvalidation("AccountsChanged", (_event, queryClient) => {
  void queryClient.invalidateQueries({ queryKey: folderKeys.all });
});
