// design-ref: settings-row, settings-modal | U5 fig:Ml8zBe:1:174 document column: a section heading over its rows, as server-options.tsx
import type { AccountDetails } from "@/shared/core-client";

import { AppPasswordRow } from "../password/app-password-row";
import { SignInAgainRow, TestConnectionRow } from "../reauth/sign-in-rows";

/** How the account signs in: "Test connection", and for `OAuth2` "Sign in again" or an app password. */
export function SignInSection({ account }: { account: AccountDetails }) {
  const oauth = account.incoming.auth === "oauth2";
  return (
    <section aria-label="Sign-in" className="flex flex-col gap-2">
      <h2 className="text-base font-semibold text-text-primary">Sign-in</h2>
      <div>
        {oauth && <SignInAgainRow account={account} />}
        <TestConnectionRow account={account} />
        {oauth && <AppPasswordRow account={account} />}
      </div>
    </section>
  );
}
