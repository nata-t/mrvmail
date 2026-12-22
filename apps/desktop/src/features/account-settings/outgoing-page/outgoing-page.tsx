// design-ref: settings-row, settings-modal | SmtpServerEdit.xhtml's fields as settings-row.tsx rows: a description row, then the server's rows; U5 fig:Ml8zBe:1:174 document column
import type { AccountDetails } from "@/shared/core-client";

import { ServerForm } from "../server-form/server-form";
import { TextRow } from "../setting-controls/setting-controls";
import { useAccountSetting } from "../use-account-edits";

// ANCHOR: outgoing_page
/** The outgoing server (`SmtpServerEdit.xhtml`): its description, then its connection. */
export function OutgoingPage({ account }: { account: AccountDetails }) {
  const save = useAccountSetting(account.id);
  return (
    <div className="flex flex-col gap-6">
      <div>
        <TextRow
          label="Description"
          description="A name for this server in lists."
          value={account.settings["smtp.description"]}
          placeholder={account.outgoing.host}
          onSave={(text) => {
            save("smtp.description", text);
          }}
        />
      </div>
      <ServerForm
        key={JSON.stringify(account.outgoing)}
        title="Outgoing server (SMTP)"
        server={account.outgoing}
      />
    </div>
  );
}
// ANCHOR_END: outgoing_page
