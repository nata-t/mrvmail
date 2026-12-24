import { useMutation, useQuery } from "@tanstack/react-query";

import {
  defineQueryKeys,
  registerInvalidation,
  toCoreError,
  useTransport,
  type AccountId,
} from "@/shared/core-client";
import { toast } from "@/shared/design-system";

export const reauthKeys = defineQueryKeys("needs-auth", {
  list: () => [],
});

// ANCHOR: needs_auth_rules
// A grant stopped working, or an account changed (signed in again, removed):
// the sidebar's warning marks refetch.
registerInvalidation("AccountNeedsAuth", (_event, queryClient) => {
  void queryClient.invalidateQueries({ queryKey: reauthKeys.all });
});
registerInvalidation("AccountsChanged", (_event, queryClient) => {
  void queryClient.invalidateQueries({ queryKey: reauthKeys.all });
});
// ANCHOR_END: needs_auth_rules

/** The accounts whose sign-in stopped working (`auth.state = "needs_auth"`). */
export function useAccountsNeedingAuth() {
  const transport = useTransport();
  return useQuery({ queryKey: reauthKeys.list(), queryFn: () => transport.accountsNeedingAuth() });
}

/** "Sign in again": the browser sign-in; resolves once the new grant is kept. */
export function useReauth() {
  const transport = useTransport();
  return useMutation({
    mutationFn: (account: AccountId) => transport.accountReauth(account),
    onSuccess: () => {
      toast("Signed in again");
    },
    onError: (error) => {
      toast(`Couldn't sign in again: ${toCoreError(error).message}`);
    },
  });
}
