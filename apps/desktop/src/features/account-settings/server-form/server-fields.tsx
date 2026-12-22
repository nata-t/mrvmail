// design-ref: settings-row, account-connect | settings-row.tsx rows with the field on the right; U10 fig:SMhKvO:2:26722 Contact Sales (fields and selects beside their labels, the error under the field in --danger); input.tsx, select.tsx
import type { ReactNode } from "react";
import { Controller, type Control, type FieldErrors, type UseFormRegister } from "react-hook-form";

import { SettingsRow } from "@/features/settings";
import {
  Input,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/design-system";

import { AUTH_OPTIONS, SECURITY_OPTIONS, type ServerFormValues } from "./server-form.schema";

export interface ServerFieldsProps {
  register: UseFormRegister<ServerFormValues>;
  control: Control<ServerFormValues>;
  errors: FieldErrors<ServerFormValues>;
}

/** The field and, under it, what is wrong with it. */
function Field({ error, children }: { error: string | undefined; children: ReactNode }) {
  return (
    <div className="flex w-56 flex-col gap-1">
      {children}
      {error && <p className="text-xs text-danger">{error}</p>}
    </div>
  );
}

function Choice(props: {
  labelId: string;
  name: "security" | "auth";
  control: Control<ServerFormValues>;
  options: readonly { value: string; label: string }[];
}) {
  return (
    <Controller
      name={props.name}
      control={props.control}
      render={({ field }) => (
        <Select value={field.value} onValueChange={field.onChange}>
          <SelectTrigger aria-labelledby={props.labelId} className="w-56" onBlur={field.onBlur}>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {props.options.map((option) => (
              <SelectItem key={option.value} value={option.value}>
                {option.label}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      )}
    />
  );
}

// ANCHOR: server_fields
/** A server's rows, in `am-server.xhtml`'s order: name, port, user, then security and sign-in. */
export function ServerFields({ register, control, errors }: ServerFieldsProps) {
  return (
    <div>
      <SettingsRow
        label="Server name"
        control={(labelId) => (
          <Field error={errors.host?.message}>
            <Input aria-labelledby={labelId} {...register("host")} />
          </Field>
        )}
      />
      <SettingsRow
        label="Port"
        control={(labelId) => (
          <Field error={errors.port?.message}>
            <Input aria-labelledby={labelId} inputMode="numeric" {...register("port")} />
          </Field>
        )}
      />
      <SettingsRow
        label="User name"
        control={(labelId) => (
          <Field error={errors.username?.message}>
            <Input aria-labelledby={labelId} autoComplete="username" {...register("username")} />
          </Field>
        )}
      />
      <SettingsRow
        label="Connection security"
        control={(labelId) => (
          <Choice labelId={labelId} name="security" control={control} options={SECURITY_OPTIONS} />
        )}
      />
      <SettingsRow
        label="Authentication method"
        control={(labelId) => (
          <Choice labelId={labelId} name="auth" control={control} options={AUTH_OPTIONS} />
        )}
      />
    </div>
  );
}
// ANCHOR_END: server_fields
