import type { AccountSummary } from "@/shared/core-client";

/** What a heading or row shows for an account. */
export interface AccountTitle {
  /** The account's name (`server.prettyName`): its address until renamed. */
  name: string;
  /** The address, only when the name differs from it. */
  address: string | null;
}

// ANCHOR: account_title
/** The account's name, with its address as secondary text once the two differ. */
export function accountTitle(
  account: Pick<AccountSummary, "display_name" | "email">,
): AccountTitle {
  const address = account.email && account.email !== account.display_name ? account.email : null;
  return { name: account.display_name, address };
}
// ANCHOR_END: account_title
