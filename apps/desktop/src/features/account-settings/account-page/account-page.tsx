// design-ref: settings-modal, settings-row, tab-bar | U5 fig:Ml8zBe:1:174 document column (back link, a 20px semibold account title, then the page); tabs.tsx segmented tabs for Thunderbird's account sub-pages (am-server, am-identity-edit, SmtpServerEdit, am-copies); settings-row.tsx rows; remove-dialog.tsx
import type { AccountDetails } from "@/shared/core-client";
import { Button, Icon, Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/design-system";

import { CopiesPage } from "../copies-page/copies-page";
import { IdentityPage } from "../identity-page/identity-page";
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
  const title = account.email ?? account.display_name;
  return (
    <section aria-label={title} className="flex flex-col gap-6">
      <div className="flex flex-col items-start gap-2">
        <Button variant="ghost" size="sm" onClick={onBack}>
          <Icon name="arrow-left" size="sm" />
          All accounts
        </Button>
        <h2 className="text-xl font-semibold text-text-primary">{title}</h2>
      </div>
      <Tabs defaultValue="server">
        <TabsList aria-label="Account settings">
          <TabsTrigger value="server">Server</TabsTrigger>
          <TabsTrigger value="identity">Identity</TabsTrigger>
          <TabsTrigger value="outgoing">Outgoing server</TabsTrigger>
          <TabsTrigger value="copies">Copies & folders</TabsTrigger>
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
          {identity && <CopiesPage identity={identity} />}
        </TabsContent>
      </Tabs>
      <section aria-label="Password and removal" className="flex flex-col gap-2">
        <h2 className="text-base font-semibold text-text-primary">Password and removal</h2>
        <div>
          <ChangePassword account={account} />
          <RemoveDialog account={account} onRemoved={onBack} />
        </div>
      </section>
    </section>
  );
}
// ANCHOR_END: account_page
