// design-ref: dropdown-menu, sidebar-section | dropdown-menu__open__dark__01 (a plain menu of labelled rows); sidebar-item__selected__light__01 (the trailing 20px "more" icon at a row's end, U4 fig:Ml8zBe:1:132); dropdown-menu.tsx; U1 Notion Icons (more, refresh)
import { useAccountDetails } from "@/features/account-settings";
import { toCoreError, useTransport, type AccountSummary } from "@/shared/core-client";
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
  Icon,
  IconButton,
  toast,
} from "@/shared/design-system";

import { useAccountSettingToggle } from "./use-account-setting-toggle";

export interface AccountMenuProps {
  account: AccountSummary;
}

// ANCHOR: account_menu
/**
 * The "···" at the end of an account's section header: **Refresh folders**
 * asks the account's supervisor to list again, and **Show unsubscribed
 * folders** flips `imap.use_subscription` (Thunderbird's "Show only
 * subscribed folders"). Subscribing itself comes in Phase 18.
 */
export function AccountMenu({ account }: AccountMenuProps) {
  const transport = useTransport();
  const details = useAccountDetails(account.id);
  const save = useAccountSettingToggle(account.id);
  const useSubscription = details.data?.settings["imap.use_subscription"] ?? true;
  const refresh = () => {
    transport.syncRefreshFolders(account.id).catch((error: unknown) => {
      toast(toCoreError(error).message);
    });
  };
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <IconButton icon="more" label={`Options for ${account.display_name}`} size="xs" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start">
        <DropdownMenuItem onSelect={refresh}>
          <Icon name="refresh" size="sm" />
          Refresh folders
        </DropdownMenuItem>
        <DropdownMenuCheckboxItem
          checked={!useSubscription}
          onCheckedChange={(show) => {
            save("imap.use_subscription", !show);
          }}
        >
          Show unsubscribed folders
        </DropdownMenuCheckboxItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
// ANCHOR_END: account_menu
