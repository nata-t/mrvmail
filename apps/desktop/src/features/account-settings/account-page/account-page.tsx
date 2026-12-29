// design-ref: settings-modal, settings-row, tab-bar | U5 fig:Ml8zBe:1:174 document column (back link, a 20px semibold account title, then the page); the account name and, once renamed, its address in --text-muted below; account-name-row.tsx; tabs.tsx segmented tabs for Thunderbird's account sub-pages (am-server, am-identity-edit, SmtpServerEdit, am-copies, am-offline); settings-row.tsx rows; remove-dialog.tsx
import type { AccountDetails } from "@/shared/core-client";
import { Button, Icon, Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/design-system";

import { AccountNameRow } from "../account-name/account-name-row";
import { accountTitle } from "../account-name/account-name.logic";
import { CopiesPage } from "../copies-page/copies-page";
import { IdentityPage } from "../identity-page/identity-page";
import { OfflinePage } from "../offline-page/offline-page";
import { OutgoingPage } from "../outgoing-page/outgoing-page";
import { ChangePassword } from "../password/change-password";
import { RemoveDialog } from "../remove-dialog/remove-dialog";
import { ServerPage } from "../server-page/server-page";

export interface AccountPageProps {
  account: AccountDetails;
  onBack: () => void;
}

// ANCHOR: account_page
/** One account's settings: Thunderbird's account manager pages as tabs, then its password and removal. */
export function AccountPage({ account, onBack }: AccountPageProps) {
  const identity = account.identities.find((i) => i.is_default) ?? account.identities[0];
  const { name, address } = accountTitle(account);
  return (
    <section aria-label={name} className="flex flex-col gap-6">
      <div className="flex flex-col items-start gap-2">
        <Button variant="ghost" size="sm" onClick={onBack}>
          <Icon name="arrow-left" size="sm" />
          All accounts
        </Button>
        <div className="flex w-full min-w-0 flex-col gap-0.5">
          <h2 className="truncate text-xl font-semibold text-text-primary">{name}</h2>
          {address && <p className="truncate text-sm text-text-muted">{address}</p>}
        </div>
      </div>
      <AccountNameRow account={account} />
      <Tabs defaultValue="server">
        <TabsList aria-label="Account settings">
          <TabsTrigger value="server">Server</TabsTrigger>
          <TabsTrigger value="identity">Identity</TabsTrigger>
          <TabsTrigger value="outgoing">Outgoing server</TabsTrigger>
          <TabsTrigger value="copies">Copies & folders</TabsTrigger>
          <TabsTrigger value="offline">Synchronization & storage</TabsTrigger>
        </TabsList>
        <TabsContent value="server" className="pt-4">
          <ServerPage account={account} />
        </TabsContent>
        <TabsContent value="identity" className="pt-4">
          {identity && <IdentityPage key={JSON.stringify(identity)} identity={identity} />}
        </TabsContent>
        <TabsContent value="outgoing" className="pt-4">
          <OutgoingPage account={account} />
        </TabsContent>
        <TabsContent value="copies" className="pt-4">
          {identity && <CopiesPage identity={identity} accountId={account.id} />}
        </TabsContent>
        <TabsContent value="offline" className="pt-4">
          <OfflinePage account={account} />
        </TabsContent>
      </Tabs>
      <section aria-label="Password and removal" className="flex flex-col gap-2">
        <h2 className="text-base font-semibold text-text-primary">Password and removal</h2>
        <div>
          {account.incoming.auth !== "oauth2" && <ChangePassword account={account} />}
          <RemoveDialog account={account} onRemoved={onBack} />
        </div>
      </section>
    </section>
  );
}
// ANCHOR_END: account_page
