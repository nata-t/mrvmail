import { useEffect } from "react";
import type { UseFormReturn } from "react-hook-form";

import { portForSecurity, securityForPort } from "./manual-config.logic";
import type { ManualConfigValues, ServerSide } from "./manual-config.schema";

type Form = Pick<UseFormReturn<ManualConfigValues>, "watch" | "setValue">;

const SIDES: readonly ServerSide[] = ["incoming", "outgoing"];

/** Moves the other field of `side` after the user changed `field` (port or security). */
function follow(form: Form, values: ManualConfigValues, side: ServerSide, field: string) {
  const { port, security } = values[side];
  const options = { shouldValidate: true, shouldDirty: true };
  if (field === "port") {
    const next = securityForPort(side, port, security);
    if (next !== security) form.setValue(`${side}.security`, next, options);
  } else if (field === "security") {
    const next = portForSecurity(side, port, security);
    if (next !== port) form.setValue(`${side}.port`, next, options);
  }
}

// ANCHOR: use_port_security_sync
/**
 * Keeps each server's port and Connection security in step while the user
 * edits them (`#adjustSSLToPort` / `#adjustPortToSSLAndProtocol`). Only
 * the user's own changes count, so the values this sets don't echo back.
 */
export function usePortSecuritySync(form: Form) {
  const { watch } = form;
  useEffect(() => {
    const subscription = watch((values, { name, type }) => {
      if (type !== "change" || !name) return;
      const [side, field] = name.split(".");
      const changed = SIDES.find((s) => s === side);
      if (changed && field) follow(form, values as ManualConfigValues, changed, field);
    });
    return () => {
      subscription.unsubscribe();
    };
  }, [form, watch]);
}
// ANCHOR_END: use_port_security_sync
