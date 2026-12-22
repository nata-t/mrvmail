// design-ref: settings-row, settings-modal | settings-row.tsx rows (14px label over a 12px muted description, an input on the right); am-main.xhtml "Account Name" (server.prettyName) at the top of Thunderbird's account page; input.tsx
import type { AccountDetails } from "@/shared/core-client";

import { TextRow } from "../setting-controls/setting-controls";
import { useRenameAccount } from "../use-account-edits";

// ANCHOR: account_name_row
/** "Account name": the name the sidebar shows, saved on blur or Enter; empty goes back to the address. */
export function AccountNameRow({ account }: { account: AccountDetails }) {
  const rename = useRenameAccount(account.id);
  return (
    <TextRow
      label="Account name"
      description="Shown in the sidebar. Leave empty to use the email address."
      value={account.display_name}
      {...(account.email ? { placeholder: account.email } : {})}
      onSave={rename}
    />
  );
}
// ANCHOR_END: account_name_row
