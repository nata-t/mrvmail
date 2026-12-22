// design-ref: settings-row, settings-modal | U10 fig:SMhKvO:2:26722 Contact Sales (name, email and company fields beside their labels); settings-row.tsx rows; button.tsx (primary Save at the section's end)
import { zodResolver } from "@hookform/resolvers/zod";
import { useMutation } from "@tanstack/react-query";
import { useForm, type UseFormRegisterReturn } from "react-hook-form";

import { SettingsRow } from "@/features/settings";
import { toCoreError, useTransport, type IdentityView } from "@/shared/core-client";
import { Button, Input, toast } from "@/shared/design-system";

import {
  identityFormSchema,
  identityFormValues,
  identityPatch,
  type IdentityFormValues,
} from "./identity-form.schema";

function TextField(props: {
  label: string;
  description: string;
  error: string | undefined;
  field: UseFormRegisterReturn;
}) {
  return (
    <SettingsRow
      label={props.label}
      description={props.description}
      control={(labelId) => (
        <div className="flex w-56 flex-col gap-1">
          <Input aria-labelledby={labelId} {...props.field} />
          {props.error && <p className="text-xs text-danger">{props.error}</p>}
        </div>
      )}
    />
  );
}

// ANCHOR: identity_page
/** The default identity (`am-identity-edit.xhtml`): who the mail is from. Keyed by the saved identity. */
export function IdentityPage({ identity }: { identity: IdentityView }) {
  const transport = useTransport();
  const { register, handleSubmit, formState } = useForm<IdentityFormValues>({
    resolver: zodResolver(identityFormSchema),
    defaultValues: identityFormValues(identity),
    mode: "onChange",
  });
  const save = useMutation({
    mutationFn: (values: IdentityFormValues) =>
      transport.accountUpdateIdentity(identityPatch(identity, values)),
    onSuccess: () => {
      toast("Identity saved");
    },
  });
  // Read every flag up front: RHF only tracks the ones a render reads.
  const { isDirty, isValid, errors } = formState;
  return (
    <form
      aria-label="Identity"
      className="flex flex-col gap-2"
      onSubmit={(event) => {
        void handleSubmit((values) => {
          save.mutate(values);
        })(event);
      }}
    >
      <TextField
        label="Your name"
        description="Shown to people who get your messages."
        error={errors.name?.message}
        field={register("name")}
      />
      <TextField
        label="Email address"
        description="The address your messages are sent from."
        error={errors.email?.message}
        field={register("email")}
      />
      <TextField
        label="Reply-to address"
        description="Replies go here instead, when set."
        error={errors.replyTo?.message}
        field={register("replyTo")}
      />
      <TextField
        label="Organization"
        description="Added to your messages' headers."
        error={errors.organization?.message}
        field={register("organization")}
      />
      {save.isError && (
        <p role="alert" className="text-sm text-danger">
          {`Couldn't save: ${toCoreError(save.error).message}`}
        </p>
      )}
      <div className="flex justify-end pt-2">
        <Button type="submit" size="sm" disabled={!isDirty || !isValid || save.isPending}>
          Save
        </Button>
      </div>
    </form>
  );
}
// ANCHOR_END: identity_page
