// design-ref: account-connect, error-state | U7 screenshots/onboarding-welcome__sign-in__light__01 (column: heading, "Email"-style labelled field, full-width accent button); inline Alert (danger) for a failed sign-in; U1 warning, lock
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { z } from "zod";

import type { SetupFailure } from "@/shared/core-client";
import { Alert, AlertDescription, AlertTitle, Button, Icon, Input } from "@/shared/design-system";

import { FormField } from "../form-field";
import { SetupColumn } from "../setup-column";
import { failureCopy } from "./verify-error.logic";

const passwordSchema = z.object({ password: z.string().min(1) });
type PasswordValues = z.infer<typeof passwordSchema>;

export interface PasswordStepProps {
  email: string;
  failure: SetupFailure | null;
  /** A core call failed without a stage, e.g. "this account already exists". */
  error: string | null;
  /** Signing in: the field and button wait. */
  busy: boolean;
  onSubmit: (password: string) => Promise<void>;
  onBack: () => void;
}

function FailureAlert({ failure, error }: Pick<PasswordStepProps, "failure" | "error">) {
  const copy = failure ? failureCopy(failure) : null;
  if (!copy && !error) return null;
  return (
    <Alert variant="danger">
      <Icon name="warning" size="sm" />
      <AlertTitle>{copy?.title ?? "Couldn't add the account"}</AlertTitle>
      <AlertDescription>{copy?.body ?? error}</AlertDescription>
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
        <FormField
          id="setup-password"
          label="Password"
          helper="It is saved in your system's keychain, never in mrvmail's files."
        >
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
