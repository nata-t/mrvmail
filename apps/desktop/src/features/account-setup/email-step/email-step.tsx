// design-ref: account-connect | U7 screenshots/onboarding-welcome__sign-in__light__01 (column without the provider buttons: heading, labelled fields with faint helper text, full-width accent "Continue"); error-state inline Alert
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";

import { Alert, AlertDescription, Button, Icon, Input } from "@/shared/design-system";

import { FormField } from "../form-field";
import { SetupColumn } from "../setup-column";
import { emailStepSchema, type EmailStepValues } from "./email-step.schema";

export interface EmailStepProps {
  /** What was typed before Back. */
  defaults: EmailStepValues;
  /** Why the core refused the last try. */
  error: string | null;
  onSubmit: (values: EmailStepValues) => Promise<void>;
}

// ANCHOR: email_step
/** Name and address; Continue starts the lookup once both are valid. */
export function EmailStep({ defaults, error, onSubmit }: EmailStepProps) {
  const { register, handleSubmit, formState } = useForm<EmailStepValues>({
    resolver: zodResolver(emailStepSchema),
    mode: "onChange",
    defaultValues: defaults,
  });
  const { errors, touchedFields, isValid, isSubmitting } = formState;
  const shown = (field: keyof EmailStepValues) =>
    touchedFields[field] ? errors[field]?.message : undefined;
  return (
    <SetupColumn title="Add your email account" subtitle="Use the address you already have">
      <form
        className="flex flex-col gap-4"
        noValidate
        onSubmit={(event) => void handleSubmit(onSubmit)(event)}
      >
        <FormField id="setup-name" label="Your name" error={shown("realName")}>
          <Input
            id="setup-name"
            autoComplete="name"
            placeholder="Ada Lovelace"
            aria-invalid={shown("realName") !== undefined}
            {...register("realName")}
          />
        </FormField>
        <FormField
          id="setup-email"
          label="Email address"
          helper="We'll look up the server settings for you."
          error={shown("email")}
        >
          <Input
            id="setup-email"
            type="email"
            autoComplete="email"
            placeholder="you@example.com"
            aria-invalid={shown("email") !== undefined}
            {...register("email")}
          />
        </FormField>
        {error && (
          <Alert variant="danger">
            <Icon name="warning" size="sm" />
            <AlertDescription>{error}</AlertDescription>
          </Alert>
        )}
        <Button type="submit" className="w-full" disabled={!isValid || isSubmitting}>
          Continue
        </Button>
      </form>
    </SetupColumn>
  );
}
// ANCHOR_END: email_step
