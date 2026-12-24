// design-ref: settings-row, settings-modal | U5 fig:Ml8zBe:1:174 document column: a section heading over its rows, as server-options.tsx
import type { AccountDetails } from "@/shared/core-client";

import { AppPasswordRow } from "../password/app-password-row";

/** How an `OAuth2` account signs in: the browser, or an app password instead. */
export function SignInSection({ account }: { account: AccountDetails }) {
  if (account.incoming.auth !== "oauth2") return null;
  return (
    <section aria-label="Sign-in" className="flex flex-col gap-2">
      <h2 className="text-base font-semibold text-text-primary">Sign-in</h2>
      <div>
        <AppPasswordRow account={account} />
      </div>
    </section>
  );
}
