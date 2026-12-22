// design-ref: settings-row, onboarding-welcome | settings-row.tsx row (label, muted description, a secondary button on the right); U7 screenshots/onboarding-welcome__sign-in__light__01 (a password field with its button); input.tsx, button.tsx
import { useMutation } from "@tanstack/react-query";
import { useState, type SubmitEvent } from "react";

import { SettingsRow } from "@/features/settings";
import { toCoreError, useTransport, type AccountDetails } from "@/shared/core-client";
import { Button, Input, toast } from "@/shared/design-system";

/** The servers that sign in with the password: both, unless one takes no sign-in. */
function passwordServers(account: AccountDetails): number[] {
  return [account.incoming, account.outgoing]
    .filter((server) => server.auth === "password" || server.auth === "cram-md5")
    .map((server) => server.id);
}

// ANCHOR: change_password
/**
 * "Change password": the new password goes from the field straight to the
 * core's keychain (`set_password`); it is read from the form on submit and
 * never kept in React state.
 */
export function ChangePassword({ account }: { account: AccountDetails }) {
  const transport = useTransport();
  const [open, setOpen] = useState(false);
  const save = useMutation({
    mutationFn: async (password: string) => {
      for (const server of passwordServers(account)) {
        await transport.accountSetPassword(server, password);
      }
    },
    onSuccess: () => {
      setOpen(false);
      toast("Password changed");
    },
  });
  const submit = (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = event.currentTarget;
    const password = new FormData(form).get("password");
    form.reset();
    if (typeof password === "string" && password !== "") save.mutate(password);
  };
  const saved = account.incoming.has_password;
  return (
    <div>
      <SettingsRow
        label="Password"
        description={saved ? "Saved in your system keychain." : "No password is saved."}
        control={() => (
          <Button
            variant="secondary"
            size="sm"
            onClick={() => {
              setOpen(!open);
            }}
          >
            {open ? "Cancel" : "Change password"}
          </Button>
        )}
      />
      {open && (
        <form
          aria-label="Change the password"
          className="flex items-center justify-end gap-2 py-2"
          onSubmit={submit}
        >
          <Input
            name="password"
            type="password"
            aria-label="New password"
            autoComplete="new-password"
            className="w-56"
          />
          <Button type="submit" size="sm" disabled={save.isPending}>
            Save password
          </Button>
        </form>
      )}
      {save.isError && (
        <p role="alert" className="text-sm text-danger">
          {`Couldn't save the password: ${toCoreError(save.error).message}`}
        </p>
      )}
    </div>
  );
}
// ANCHOR_END: change_password
