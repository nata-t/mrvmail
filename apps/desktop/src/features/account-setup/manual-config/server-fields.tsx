// design-ref: account-connect, settings-row | U10 figma-export/contact-sales-page (labels above fields, two fields per row where they pair, selects with a chevron)
import { Controller, type Control, type FieldErrors, type UseFormRegister } from "react-hook-form";

import {
  Input,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/design-system";

import { FormField } from "../form-field";
import type { ManualConfigValues, ServerSide } from "./manual-config.schema";

export interface ServerFieldsProps {
  side: ServerSide;
  title: string;
  register: UseFormRegister<ManualConfigValues>;
  control: Control<ManualConfigValues>;
  errors: FieldErrors<ManualConfigValues>;
  /** The sign-in methods this side offers, as [value, label]. */
  authOptions: readonly (readonly [ManualConfigValues[ServerSide]["auth"], string])[];
}

const SECURITY_OPTIONS = [
  ["tls", "SSL/TLS"],
  ["starttls", "STARTTLS"],
  ["none", "None"],
] as const;

function Choice(props: {
  id: string;
  name: `${ServerSide}.security` | `${ServerSide}.auth`;
  control: Control<ManualConfigValues>;
  options: readonly (readonly [string, string])[];
}) {
  return (
    <Controller
      name={props.name}
      control={props.control}
      render={({ field }) => (
        <Select value={field.value} onValueChange={field.onChange}>
          <SelectTrigger id={props.id} className="w-full" onBlur={field.onBlur}>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {props.options.map(([value, label]) => (
              <SelectItem key={value} value={value}>
                {label}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      )}
    />
  );
}

// ANCHOR: server_fields
/** One server: host and port, encryption and sign-in, then the username. */
export function ServerFields({
  side,
  title,
  register,
  control,
  errors,
  authOptions,
}: ServerFieldsProps) {
  const id = (field: string) => `setup-${side}-${field}`;
  const failed = errors[side];
  return (
    <fieldset className="flex flex-col gap-4">
      <legend className="pb-4 text-sm font-semibold text-text-primary">{title}</legend>
      <div className="flex gap-3">
        <FormField
          id={id("host")}
          label="Hostname"
          className="flex-1"
          error={failed?.host?.message}
        >
          <Input id={id("host")} placeholder="mail.example.com" {...register(`${side}.host`)} />
        </FormField>
        <FormField id={id("port")} label="Port" className="w-24" error={failed?.port?.message}>
          <Input
            id={id("port")}
            inputMode="numeric"
            placeholder="Auto"
            {...register(`${side}.port`)}
          />
        </FormField>
      </div>
      <div className="flex gap-3">
        <FormField id={id("security")} label="Connection security" className="flex-1">
          <Choice
            id={id("security")}
            name={`${side}.security`}
            control={control}
            options={SECURITY_OPTIONS}
          />
        </FormField>
        <FormField id={id("auth")} label="Authentication" className="flex-1">
          <Choice id={id("auth")} name={`${side}.auth`} control={control} options={authOptions} />
        </FormField>
      </div>
      <FormField id={id("username")} label="Username">
        <Input id={id("username")} autoComplete="username" {...register(`${side}.username`)} />
      </FormField>
    </fieldset>
  );
}
// ANCHOR_END: server_fields
