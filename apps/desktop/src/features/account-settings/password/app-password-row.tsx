// design-ref: settings-row | settings-row.tsx row (label, muted description, a secondary button on the right) with change-password.tsx's inline field; U7 screenshots/onboarding-welcome__sign-in__light__01 (a password field with its button)
import { useMutation } from "@tanstack/react-query";
import { useState, type SubmitEvent } from "react";

import { SettingsRow } from "@/features/settings";
import {
  toCoreError,
  useTransport,
  type AccountDetails,
  type ServerView,
} from "@/shared/core-client";
import { Button, Input, toast } from "@/shared/design-system";

/** The account's servers that sign in through the browser. */
function oauthServers(account: AccountDetails): ServerView[] {
  return [account.incoming, account.outgoing].filter((server) => server.auth === "oauth2");
}

// ANCHOR: app_password_row
/**
 * "Use an app password instead" for an `OAuth2` account: the password goes to
 * the keychain first, then each server switches to password sign-in, which
 * the core proves with a real login before saving (`update_server`).
 */
export function AppPasswordRow({ account }: { account: AccountDetails }) {
  const transport = useTransport();
  const [open, setOpen] = useState(false);
  const save = useMutation({
    mutationFn: async (password: string) => {
      for (const server of oauthServers(account)) {
        await transport.accountSetPassword(server.id, password);
        const { id, host, port, security, username } = server;
        await transport.accountUpdateServer({
          server_id: id,
          host,
          port,
          security,
          username,
          auth: "password",
        });
      }
    },
    onSuccess: () => {
      setOpen(false);
      toast("Signs in with the app password now");
    },
  });
  const submit = (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = event.currentTarget;
    const password = new FormData(form).get("password");
    form.reset();
    if (typeof password === "string" && password !== "") save.mutate(password);
  };
  return (
    <>
      <SettingsRow
        label="App password"
        description="Sign in with a password your provider made for mrvmail, instead of the browser."
        control={() => (
          <Button
            variant="secondary"
            size="sm"
            onClick={() => {
              setOpen(!open);
            }}
          >
            {open ? "Cancel" : "Use an app password instead"}
          </Button>
        )}
      />
      {open && (
        <form
          aria-label="Use an app password"
          className="flex items-center justify-end gap-2 py-2"
          onSubmit={submit}
        >
          <Input
            name="password"
            type="password"
            aria-label="The app password from your provider"
            autoComplete="new-password"
            className="w-56"
          />
          <Button type="submit" size="sm" disabled={save.isPending}>
            Save and sign in
          </Button>
        </form>
      )}
      {save.isError && (
        <p role="alert" className="text-sm text-danger">
          {`Couldn't switch to the app password: ${toCoreError(save.error).message}`}
        </p>
      )}
    </>
  );
}
// ANCHOR_END: app_password_row
