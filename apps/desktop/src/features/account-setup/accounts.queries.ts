import { useQuery } from "@tanstack/react-query";

import { defineQueryKeys, registerInvalidation, useTransport } from "@/shared/core-client";

export const accountKeys = defineQueryKeys("accounts", {
  list: () => [],
});

// ANCHOR: accounts_changed_rule
// An account was added or removed: the list (welcome screen, sidebar) refetches.
registerInvalidation("AccountsChanged", (_event, queryClient) => {
  void queryClient.invalidateQueries({ queryKey: accountKeys.all });
});
// ANCHOR_END: accounts_changed_rule

/** Every account, Local Folders included, in sidebar order. */
export function useAccounts() {
  const transport = useTransport();
  return useQuery({ queryKey: accountKeys.list(), queryFn: () => transport.accountsList() });
}
