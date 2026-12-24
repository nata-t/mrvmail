// design-ref: settings-row, error-state | settings-row.tsx rows (label, muted description, a secondary button on the right) as change-password.tsx; the danger text line under a row for a failed check; U1 browser
import { useMutation } from "@tanstack/react-query";

import { SettingsRow } from "@/features/settings";
import { toCoreError, useTransport, type AccountDetails } from "@/shared/core-client";
import { Button, toast } from "@/shared/design-system";

import { useAccountsNeedingAuth, useReauth } from "./reauth.queries";

// ANCHOR: sign_in_again_row
/** "Sign in again" for an `OAuth2` account: the browser sign-in with its address. */
export function SignInAgainRow({ account }: { account: AccountDetails }) {
  const reauth = useReauth();
  const needing = useAccountsNeedingAuth();
  const needsAuth = needing.data?.includes(account.id) ?? false;
  return (
    <SettingsRow
      label="Browser sign-in"
      description={
        needsAuth
          ? "The sign-in stopped working. Sign in again to keep getting mail."
          : "Signs in with your provider's account in the browser."
      }
      control={() => (
        <Button
          variant="secondary"
          size="sm"
          disabled={reauth.isPending}
          onClick={() => {
            reauth.mutate(account.id);
          }}
        >
          {reauth.isPending ? "Waiting for the browser…" : "Sign in again"}
        </Button>
      )}
    />
  );
}
// ANCHOR_END: sign_in_again_row

/** "Test connection": both logins with what is stored (`check_login`). */
export function TestConnectionRow({ account }: { account: AccountDetails }) {
  const transport = useTransport();
  const check = useMutation({
    mutationFn: () => transport.accountCheckLogin(account.id),
    onSuccess: () => {
      toast("Both servers accepted the sign-in");
    },
  });
  return (
    <>
      <SettingsRow
        label="Test connection"
        description="Signs in to the incoming and outgoing servers with what is saved."
        control={() => (
          <Button
            variant="secondary"
            size="sm"
            disabled={check.isPending}
            onClick={() => {
              check.mutate();
            }}
          >
            {check.isPending ? "Testing…" : "Test connection"}
          </Button>
        )}
      />
      {check.isError && (
        <p role="alert" className="text-sm text-danger">
          {`The test failed: ${toCoreError(check.error).message}`}
        </p>
      )}
    </>
  );
}
