// design-ref: sidebar, sidebar-section, sidebar-item, sync-status, toast | sidebar__default__light__01 (a collapsible group, then footer rows pinned to the bottom of the sidebar); sidebar-item rows (an account row shows its name, its address on hover, and opens its settings page); U1 user, plus, warning (an account that needs sign-in, in --danger at the row's end, where the reference puts counts); account-status-dot.tsx before it; the "Sign in again" toast (toast.tsx action)
import { openAccountSetup, useAccounts } from "@/features/account-setup";
import {
  openAccountSettings,
  useAccountsNeedingAuth,
  useNeedsAuthToast,
} from "@/features/account-settings";
import { Icon } from "@/shared/design-system";

import { SidebarItem } from "../sidebar-item/sidebar-item";
import { SidebarSection } from "../sidebar-section/sidebar-section";
import { AccountStatusDot } from "./account-status-dot";
import { useAccountStatusFeed } from "./account-status.store";

export interface AccountsSectionProps {
  collapsed: boolean;
  onToggle: () => void;
}

/** The warning at the end of an account row whose sign-in stopped working. */
function NeedsSignIn() {
  return (
    <span role="img" aria-label="Needs sign-in" title="Needs sign-in" className="text-danger">
      <Icon name="warning" size="sm" />
    </span>
  );
}

// ANCHOR: accounts_section
/**
 * The mail accounts at the bottom of the sidebar, each opening its
 * settings page, and the "Add account" footer row that opens the Add
 * Account tab. The list refetches on `AccountsChanged`.
 */
export function AccountsSection({ collapsed, onToggle }: AccountsSectionProps) {
  const accounts = useAccounts();
  const needing = useAccountsNeedingAuth().data ?? [];
  useNeedsAuthToast();
  useAccountStatusFeed();
  const mail = (accounts.data ?? []).filter((account) => account.kind !== "local");
  return (
    <div className="mt-auto flex flex-col gap-2">
      {mail.length > 0 && (
        <SidebarSection title="Accounts" collapsed={collapsed} onToggle={onToggle}>
          <ul className="flex flex-col gap-0.5">
            {mail.map((account) => (
              <li key={account.id}>
                <SidebarItem
                  icon="user"
                  label={account.display_name}
                  {...(account.email ? { title: account.email } : {})}
                  onClick={() => {
                    openAccountSettings(account.id);
                  }}
                  trailing={
                    <>
                      <AccountStatusDot account={account.id} />
                      {needing.includes(account.id) && <NeedsSignIn />}
                    </>
                  }
                />
              </li>
            ))}
          </ul>
        </SidebarSection>
      )}
      <SidebarItem
        icon="plus"
        label="Add account"
        onClick={() => {
          openAccountSetup();
        }}
      />
    </div>
  );
}
// ANCHOR_END: accounts_section
