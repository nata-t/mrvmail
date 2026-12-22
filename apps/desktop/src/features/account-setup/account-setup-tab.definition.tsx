// design-ref: account-connect | U7; the account-setup tab type renders account-setup.tsx; U1 "user" icon for its tab
import { z } from "zod";

import { restoreWith, type TabTypeDefinition } from "@/features/tabs";

import { AccountSetupView } from "./account-setup";

export type AccountSetupTabState = Record<string, never>;

// ANCHOR: account_setup_tab_type
/**
 * The Add Account tab: one at most. A setup lives in the core's memory, so
 * the tab isn't saved with the session.
 */
export const accountSetupTabType: TabTypeDefinition<AccountSetupTabState> = {
  type: "account-setup",
  maxTabs: 1,
  canClose: () => true,
  title: () => "Add account",
  icon: "user",
  render: () => <AccountSetupView />,
  persist: () => null,
  restore: restoreWith(z.object({}).strict()),
};
// ANCHOR_END: account_setup_tab_type
