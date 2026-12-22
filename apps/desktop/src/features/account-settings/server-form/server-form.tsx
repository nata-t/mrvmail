// design-ref: settings-row, settings-modal | U5 fig:Ml8zBe:1:174 document column (a 16px semibold section title over its rows); settings-row.tsx rows; button.tsx (primary Save at the section's end); error-state copy in --danger under the rows
import { zodResolver } from "@hookform/resolvers/zod";
import { useMutation } from "@tanstack/react-query";
import { useId } from "react";
import { useForm } from "react-hook-form";

import { toCoreError, useTransport, type ServerView } from "@/shared/core-client";
import { Button, toast } from "@/shared/design-system";

import { ServerFields } from "./server-fields";
import {
  serverFormSchema,
  serverFormValues,
  serverPatch,
  type ServerFormValues,
} from "./server-form.schema";

export interface ServerFormProps {
  title: string;
  server: ServerView;
}

// ANCHOR: server_form
/**
 * A server's connection settings. Saving a changed login signs in first
 * (`update_server`); when that fails, the core keeps the old values and
 * its message shows under the rows. Give it a `key` from the saved server,
 * so a save or a refetch starts the form again from the stored values.
 */
export function ServerForm({ title, server }: ServerFormProps) {
  const transport = useTransport();
  const headingId = useId();
  const { register, control, handleSubmit, formState, reset } = useForm<ServerFormValues>({
    resolver: zodResolver(serverFormSchema),
    defaultValues: serverFormValues(server),
    mode: "onChange",
  });
  // Read every flag up front: RHF only tracks the ones a render reads.
  const { isDirty, isValid, errors } = formState;
  const save = useMutation({
    mutationFn: (values: ServerFormValues) =>
      transport.accountUpdateServer(serverPatch(server, values)),
    onSuccess: () => {
      toast("Server settings saved");
    },
  });
  return (
    <form
      aria-labelledby={headingId}
      className="flex flex-col gap-2"
      onSubmit={(event) => {
        void handleSubmit((values) => {
          save.mutate(values);
        })(event);
      }}
    >
      <h2 id={headingId} className="text-base font-semibold text-text-primary">
        {title}
      </h2>
      <ServerFields register={register} control={control} errors={errors} />
      {save.isError && (
        <p role="alert" className="text-sm text-danger">
          {`Couldn't save: ${toCoreError(save.error).message}. The old settings are kept.`}
        </p>
      )}
      <div className="flex justify-end gap-2 pt-2">
        <Button
          type="button"
          variant="ghost"
          size="sm"
          disabled={!isDirty || save.isPending}
          onClick={() => {
            save.reset();
            reset(serverFormValues(server));
          }}
        >
          Undo changes
        </Button>
        <Button type="submit" size="sm" disabled={!isDirty || !isValid || save.isPending}>
          {save.isPending ? "Checking the server…" : "Save"}
        </Button>
      </div>
    </form>
  );
}
// ANCHOR_END: server_form
