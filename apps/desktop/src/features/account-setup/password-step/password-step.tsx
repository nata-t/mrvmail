// design-ref: account-connect, error-state | U7 screenshots/onboarding-welcome__sign-in__light__01 (column: heading, "Email"-style labelled field, full-width accent button); inline Alert (danger) for a failed sign-in, with the notice card's accent link ("Edit server settings"); U1 warning, lock
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { z } from "zod";

import { Alert, AlertDescription, AlertTitle, Button, Icon, Input } from "@/shared/design-system";

import type { FailedLogin } from "../account-setup.types";
import { FormField } from "../form-field";
import { SetupColumn } from "../setup-column";
import { failureCopy } from "./verify-error.logic";

const passwordSchema = z.object({ password: z.string().min(1) });
type PasswordValues = z.infer<typeof passwordSchema>;

export interface PasswordStepProps {
  email: string;
  /** Why and on which server the last sign-in failed. */
  failed: FailedLogin | null;
  /** A core call failed without a stage, e.g. "this account already exists". */
  error: string | null;
  /** Signing in: the field and button wait. */
  busy: boolean;
  onSubmit: (password: string) => Promise<void>;
  /** Back to the manual form with the settings as they were tried. */
  onEditServers: () => void;
  onBack: () => void;
}

type FailureAlertProps = Pick<PasswordStepProps, "failed" | "error" | "onEditServers">;

/** The failed sign-in, with a way to the server settings when they may be at fault. */
function FailureAlert({ failed, error, onEditServers }: FailureAlertProps) {
  const copy = failed ? failureCopy(failed) : null;
  if (!copy && !error) return null;
  return (
    <Alert variant="danger">
      <Icon name="warning" size="sm" />
      <AlertTitle>{copy?.title ?? "Couldn't add the account"}</AlertTitle>
      <AlertDescription>{copy?.body ?? error}</AlertDescription>
      {failed && (
        <Button
          type="button"
          variant="link"
          size="sm"
          className="justify-self-start px-0"
          onClick={onEditServers}
        >
          Edit server settings
        </Button>
      )}
    </Alert>
  );
}

// ANCHOR: password_step
/** The password, then Sign in: both servers are tried before anything is saved. */
export function PasswordStep(props: PasswordStepProps) {
  const { email, busy, onSubmit, onBack } = props;
  const { register, handleSubmit, formState } = useForm<PasswordValues>({
    resolver: zodResolver(passwordSchema),
    mode: "onChange",
    defaultValues: { password: "" },
  });
  const submit = handleSubmit(({ password }) => onSubmit(password));
  return (
    <SetupColumn title={email} subtitle="Enter your password" onBack={busy ? undefined : onBack}>
      <form className="flex flex-col gap-4" noValidate onSubmit={(event) => void submit(event)}>
        <FormField id="setup-password" label="Password" helper="Kept in your system's keychain.">
          <Input
            id="setup-password"
            type="password"
            autoComplete="current-password"
            // eslint-disable-next-line jsx-a11y/no-autofocus -- the only field of the step
            autoFocus
            disabled={busy}
            {...register("password")}
          />
        </FormField>
        {!busy && <FailureAlert {...props} />}
        <Button type="submit" className="w-full" disabled={busy || !formState.isValid}>
          {busy && <Icon name="lock" size="sm" />}
          {busy ? "Signing in…" : "Sign in"}
        </Button>
      </form>
    </SetupColumn>
  );
}
// ANCHOR_END: password_step
