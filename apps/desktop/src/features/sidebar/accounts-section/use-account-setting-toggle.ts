import { useMutation } from "@tanstack/react-query";

import {
  toCoreError,
  useTransport,
  type AccountId,
  type AccountSettingKey,
  type JsonValue,
} from "@/shared/core-client";
import { toast } from "@/shared/design-system";

/** Saves one account setting from the sidebar; the core's `AccountsChanged` refetches what shows it. */
export function useAccountSettingToggle(accountId: AccountId) {
  const transport = useTransport();
  const mutation = useMutation({
    mutationFn: ({ key, value }: { key: AccountSettingKey; value: JsonValue }) =>
      transport.accountSettingSet(accountId, key, value),
    onError: (error: unknown) => {
      toast(toCoreError(error).message);
    },
  });
  return (key: AccountSettingKey, value: JsonValue) => {
    mutation.mutate({ key, value });
  };
}
