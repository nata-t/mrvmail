// design-ref: settings-modal, settings-row, notifications-desktop | same build as privacy-page: U9/U11 Enterprise security sections (a short explanation over a list of controls) and settings-row rows (14px label, 12px muted description, switch on the right, --divider between rows); U5 document column
import { useAccounts } from "@/features/account-setup";
import { Switch } from "@/shared/design-system";

import { SettingsRow } from "../settings-page/settings-row";
import { ALERT_SWITCHES, useAccountNotify, useAlertSwitch } from "./notifications.settings";
import { TrayRows } from "./tray-rows/tray-rows";

function AlertRow({ entry }: { entry: (typeof ALERT_SWITCHES)[number] }) {
  const [on, setOn] = useAlertSwitch(entry.key);
  return (
    <SettingsRow
      label={entry.label}
      description={entry.description}
      control={(labelId) => (
        <Switch aria-labelledby={labelId} checked={on} onCheckedChange={setOn} />
      )}
    />
  );
}

function AccountRow({ account, name }: { account: number; name: string }) {
  const [on, setOn] = useAccountNotify(account);
  return (
    <SettingsRow
      label={name}
      description="Notify for this account"
      control={(labelId) => (
        <Switch aria-labelledby={labelId} checked={on} onCheckedChange={setOn} />
      )}
    />
  );
}

// ANCHOR: notifications_page
/** What a new-mail notification shows, which accounts notify (10.4.7), and the tray (10.5.5). */
export function NotificationsPage() {
  const accounts = useAccounts().data ?? [];
  return (
    <div className="flex flex-col gap-8">
      <section aria-labelledby="alerts-heading" className="flex flex-col gap-2">
        <h2 id="alerts-heading" className="text-base font-semibold text-text-primary">
          New mail
        </h2>
        <p className="text-sm text-text-secondary">
          New messages in your inboxes and ordinary folders show a desktop notification. Sent,
          Drafts, Junk and other special folders never do.
        </p>
        <div>
          {ALERT_SWITCHES.map((entry) => (
            <AlertRow key={entry.key} entry={entry} />
          ))}
        </div>
      </section>
      {accounts.length > 0 && (
        <section aria-labelledby="accounts-heading" className="flex flex-col gap-2">
          <h2 id="accounts-heading" className="text-base font-semibold text-text-primary">
            Accounts
          </h2>
          <div>
            {accounts.map((account) => (
              <AccountRow key={account.id} account={account.id} name={account.display_name} />
            ))}
          </div>
        </section>
      )}
      <TrayRows />
    </div>
  );
}
// ANCHOR_END: notifications_page
