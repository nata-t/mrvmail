import { openSettings } from "@/features/settings";
import type { AccountId } from "@/shared/core-client";

import { useSelectedAccount } from "./selected-account.store";

// ANCHOR: open_account_settings
/** Opens the settings tab on one account's page (the sidebar's account rows). */
export function openAccountSettings(accountId: AccountId): void {
  useSelectedAccount.getState().select(accountId);
  openSettings("accounts");
}
// ANCHOR_END: open_account_settings
