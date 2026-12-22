import type { AccountConfig } from "@/shared/core-client";

import type { AccountSetupState } from "./account-setup.types";

// What the Add Account flow does when a core call itself fails, and the
// re-test of the manual form. Pure functions, as in account-setup.logic.ts.

// ANCHOR: call_failed
/**
 * A core call failed with `message` and no stage explains it: starting
 * (a bad address), re-testing, or saving ("this account already exists").
 * A running login goes back to the password step; other steps stay.
 */
export function callFailed(state: AccountSetupState, message: string): AccountSetupState {
  switch (state.step.kind) {
    case "verifying":
      return { ...state, error: message, step: { kind: "password", failure: null } };
    case "looking-up":
      if (state.config) return { ...state, error: message, step: { kind: "manual-config" } };
      return { ...state, error: message, setupId: null, step: { kind: "email" } };
    default:
      return { ...state, error: message };
  }
}
// ANCHOR_END: call_failed

/**
 * "Re-test" on the manual form: guessing runs again from `partial`, so the
 * screen goes back to looking up (`email-manual-incoming-form.mjs`).
 */
export function retestStarted(state: AccountSetupState, partial: AccountConfig): AccountSetupState {
  if (state.step.kind !== "manual-config" || state.setupId === null) return state;
  const config: AccountConfig = { ...partial, source: { kind: "user" } };
  return { ...state, config, error: null, found: false, step: { kind: "looking-up", probe: null } };
}
