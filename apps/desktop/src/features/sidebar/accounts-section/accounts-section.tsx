// design-ref: sidebar, sidebar-section, sidebar-item | sidebar__default__light__01 (a collapsible group, then footer rows pinned to the bottom of the sidebar); sidebar-item rows; U1 user, plus
import { openAccountSetup, useAccounts } from "@/features/account-setup";

import { SidebarItem } from "../sidebar-item/sidebar-item";
import { SidebarSection } from "../sidebar-section/sidebar-section";

export interface AccountsSectionProps {
  collapsed: boolean;
  onToggle: () => void;
}

// ANCHOR: accounts_section
/**
 * The mail accounts at the bottom of the sidebar, and the "Add account"
 * footer row that opens the Add Account tab. The list refetches on
 * `AccountsChanged`.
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
                {/* TODO(phase-6.7.3): open the account's settings page. */}
                <SidebarItem icon="user" label={account.email ?? account.display_name} />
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
