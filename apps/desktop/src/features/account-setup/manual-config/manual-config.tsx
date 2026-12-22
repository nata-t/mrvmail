// design-ref: account-connect, settings-row, error-state | U10 figma-export/contact-sales-page (form column: two sections of labelled fields, a small notice, left-aligned buttons); error-state with U2 sync-error (office-club puzzle) when nothing was found; inline Alert for a failed re-test; U1 warning
import { zodResolver } from "@hookform/resolvers/zod";
import { useState } from "react";
import { useForm, useWatch } from "react-hook-form";

import type { AccountConfig } from "@/shared/core-client";
import { Alert, AlertDescription, Button, ErrorState, Icon } from "@/shared/design-system";

import { SetupColumn } from "../setup-column";
import { IncomingForm } from "./incoming-form";
import { configOf, formValuesOf, isComplete } from "./manual-config.logic";
import { manualConfigSchema, type ManualConfigValues } from "./manual-config.schema";
import { OutgoingForm } from "./outgoing-form";
import { usePortSecuritySync } from "./use-port-security-sync";

export interface ManualConfigProps {
  config: AccountConfig | null;
  identity: { email: string; realName: string };
  /** The lookup found a config; otherwise this screen says nothing was found. */
  found: boolean;
  error: string | null;
  onRetest: (partial: AccountConfig) => Promise<void>;
  onContinue: (config: AccountConfig) => void;
  onBack: () => void;
}

/** What the screen says about the last lookup, above the buttons. */
function LookupNotice({
  config,
  found,
  error,
}: Pick<ManualConfigProps, "config" | "found" | "error">) {
  const message =
    error ??
    (config && !found
      ? "No server answered with these settings. Check the host names and ports, then try again."
      : null);
  if (!message) return null;
  return (
    <Alert variant="danger">
      <Icon name="warning" size="sm" />
      <AlertDescription>{message}</AlertDescription>
    </Alert>
  );
}

function ManualForm(props: ManualConfigProps) {
  const { config, identity, onRetest, onContinue } = props;
  const form = useForm<ManualConfigValues>({
    resolver: zodResolver(manualConfigSchema),
    mode: "onChange",
    defaultValues: formValuesOf(config, identity.email),
  });
  const { register, control, handleSubmit, formState } = form;
  usePortSecuritySync(form);
  const typed = useWatch({ control }) as ManualConfigValues;
  const complete = formState.isValid && isComplete(typed);
  const retest = handleSubmit((values) => {
    void onRetest(configOf(values, identity));
  });
  const submit = handleSubmit((values) => {
    onContinue(configOf(values, identity));
  });
  const fields = { register, control, errors: formState.errors };
  return (
    <form className="flex flex-col gap-8" noValidate onSubmit={(event) => void submit(event)}>
      <IncomingForm {...fields} />
      <OutgoingForm {...fields} />
      <div className="flex flex-col gap-4">
        <p className="text-xs text-text-muted">
          Leave a host or port empty and choose Re-test to look for it.
        </p>
        <LookupNotice {...props} />
        <div className="flex items-center gap-2">
          <Button type="submit" disabled={!complete}>
            Continue
          </Button>
          <Button type="button" variant="secondary" onClick={() => void retest()}>
            Re-test
          </Button>
        </div>
      </div>
    </form>
  );
}

// ANCHOR: manual_config
/** The manual form; when the lookup found nothing it first says so. */
export function ManualConfig(props: ManualConfigProps) {
  const domain = props.identity.email.split("@")[1] ?? "";
  const [editing, setEditing] = useState(props.found || props.config !== null);
  if (!editing) {
    return (
      <SetupColumn title="Server settings" subtitle={domain} width="form" onBack={props.onBack}>
        <ErrorState
          moment="sync-error"
          size="inline"
          title={`Couldn't find settings for ${domain}`}
          body="Your provider publishes them in its help pages. Enter them here, or go back and check the address."
          action={
            <Button
              onClick={() => {
                setEditing(true);
              }}
            >
              Configure manually
            </Button>
          }
        />
      </SetupColumn>
    );
  }
  return (
    <SetupColumn title="Server settings" subtitle={domain} width="form" onBack={props.onBack}>
      <ManualForm {...props} />
    </SetupColumn>
  );
}
// ANCHOR_END: manual_config
