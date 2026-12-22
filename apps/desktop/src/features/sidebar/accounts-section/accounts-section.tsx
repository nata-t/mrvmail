// design-ref: sidebar, sidebar-section, sidebar-item | sidebar__default__light__01 (a collapsible group, then footer rows pinned to the bottom of the sidebar); sidebar-item rows (an account row shows its name, its address on hover, and opens its settings page); U1 user, plus
import { openAccountSetup, useAccounts } from "@/features/account-setup";
import { openAccountSettings } from "@/features/account-settings";

import { SidebarItem } from "../sidebar-item/sidebar-item";
import { SidebarSection } from "../sidebar-section/sidebar-section";

export interface AccountsSectionProps {
  collapsed: boolean;
  onToggle: () => void;
}

// ANCHOR: accounts_section
/**
 * The mail accounts at the bottom of the sidebar, each opening its
 * settings page, and the "Add account" footer row that opens the Add
 * Account tab. The list refetches on `AccountsChanged`.
 */
export function AccountsSection({ collapsed, onToggle }: AccountsSectionProps) {
  const accounts = useAccounts();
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
