// design-ref: settings-modal | registration only: puts the Accounts page (account-settings) into the settings tab's page list; no markup of its own
import { AccountsPage } from "@/features/account-settings";
import { registerSettingsPage } from "@/features/settings";

// ANCHOR: register_settings_pages
/** The settings pages other features fill; the settings tab never imports them itself. */
export function registerAppSettingsPages(): void {
  registerSettingsPage("accounts", () => <AccountsPage />);
}
// ANCHOR_END: register_settings_pages
