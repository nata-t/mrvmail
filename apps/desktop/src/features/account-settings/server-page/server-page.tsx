// design-ref: settings-row, settings-modal | U5 fig:Ml8zBe:1:174 document column: the server's rows, then its option sections, 24 apart (gap-6)
import type { AccountDetails } from "@/shared/core-client";

import { ServerForm } from "../server-form/server-form";
import { ServerOptions } from "./server-options";

/** Server settings (`am-server.xhtml`): the incoming server, then how and when mail is checked. */
export function ServerPage({ account }: { account: AccountDetails }) {
  return (
    <div className="flex flex-col gap-6">
      <ServerForm
        key={JSON.stringify(account.incoming)}
        title="Incoming server (IMAP)"
        server={account.incoming}
      />
      <ServerOptions account={account} />
    </div>
  );
}
