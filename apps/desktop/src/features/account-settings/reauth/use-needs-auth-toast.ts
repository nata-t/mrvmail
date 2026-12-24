import { useAccounts } from "@/features/account-setup";
import { useCoreEvent } from "@/shared/core-client";
import { toast } from "@/shared/design-system";

import { useReauth } from "./reauth.queries";

// ANCHOR: use_needs_auth_toast
/**
 * When an account's grant stops working (`AccountNeedsAuth`), a toast offers
 * "Sign in again". The browser opens only when the user asks (7.3.4).
 */
export function useNeedsAuthToast() {
  const accounts = useAccounts();
  const reauth = useReauth();
  useCoreEvent("AccountNeedsAuth", ({ account }) => {
    const name = accounts.data?.find((a) => a.id === account)?.display_name ?? "An account";
    toast(`${name} needs you to sign in again`, {
      id: `needs-auth-${String(account)}`,
      action: {
        label: "Sign in again",
        onClick: () => {
          reauth.mutate(account);
        },
      },
    });
  });
}
// ANCHOR_END: use_needs_auth_toast
