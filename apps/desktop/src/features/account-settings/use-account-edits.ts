import { useMutation } from "@tanstack/react-query";

import { toast } from "@/shared/design-system";
import {
  toCoreError,
  useTransport,
  type AccountId,
  type AccountSettingKey,
  type IdentityId,
  type IdentitySettingKey,
  type JsonValue,
} from "@/shared/core-client";

/** A failed save shows the core's message; the page refetches on `AccountsChanged` either way. */
function failed(error: unknown): void {
  toast(toCoreError(error).message);
}

// ANCHOR: use_account_setting
/** Saves one account setting at once, as a switch or select changes. */
export function useAccountSetting(accountId: AccountId) {
  const transport = useTransport();
  const mutation = useMutation({
    mutationFn: ({ key, value }: { key: AccountSettingKey; value: JsonValue }) =>
      transport.accountSettingSet(accountId, key, value),
    onError: failed,
  });
  return (key: AccountSettingKey, value: JsonValue) => {
    mutation.mutate({ key, value });
  };
}
// ANCHOR_END: use_account_setting

/** Saves one identity setting at once. */
export function useIdentitySetting(identityId: IdentityId) {
  const transport = useTransport();
  const mutation = useMutation({
    mutationFn: ({ key, value }: { key: IdentitySettingKey; value: JsonValue }) =>
      transport.identitySettingSet(identityId, key, value),
    onError: failed,
  });
  return (key: IdentitySettingKey, value: JsonValue) => {
    mutation.mutate({ key, value });
  };
}

/** Renames the account as its name field is left; an empty name goes back to the address. */
export function useRenameAccount(accountId: AccountId) {
  const transport = useTransport();
  const mutation = useMutation({
    mutationFn: (name: string) => transport.accountRename(accountId, name),
    onError: failed,
  });
  return (name: string) => {
    mutation.mutate(name);
  };
}
