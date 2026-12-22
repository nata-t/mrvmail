import type { AccountSummary } from "@/shared/core-client";

/** An account that sends and receives mail: anything but Local Folders. */
export function hasMailAccount(accounts: readonly AccountSummary[]): boolean {
  return accounts.some((account) => account.kind !== "local");
}

export interface WelcomeInputs {
  accounts: readonly AccountSummary[];
  /** "Use local folders only" was chosen once; the welcome never comes back. */
  localFoldersOnly: boolean;
  /** The Add Account tab is open, so the user is already adding one. */
  addingAccount: boolean;
}

// ANCHOR: shows_welcome
/** The first-run welcome replaces the tabs until there is a mail account or a choice. */
export function showsWelcome({
  accounts,
  localFoldersOnly,
  addingAccount,
}: WelcomeInputs): boolean {
  return !hasMailAccount(accounts) && !localFoldersOnly && !addingAccount;
}
// ANCHOR_END: shows_welcome
