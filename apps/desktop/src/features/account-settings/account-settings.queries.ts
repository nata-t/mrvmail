import { useQuery } from "@tanstack/react-query";

import {
  defineQueryKeys,
  registerInvalidation,
  useTransport,
  type AccountId,
} from "@/shared/core-client";

export const accountSettingsKeys = defineQueryKeys("account-settings", {
  details: (id: AccountId) => [id],
});

// Every edit and removal announces AccountsChanged: the open page refetches.
registerInvalidation("AccountsChanged", (_event, queryClient) => {
  void queryClient.invalidateQueries({ queryKey: accountSettingsKeys.all });
});

/** One account's servers, identities and settings, as the pages edit them. */
export function useAccountDetails(id: AccountId) {
  const transport = useTransport();
  return useQuery({
    queryKey: accountSettingsKeys.details(id),
    queryFn: () => transport.accountDetails(id),
  });
}
