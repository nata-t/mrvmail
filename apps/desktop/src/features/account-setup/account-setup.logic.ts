import type { AccountConfig, AccountId, SetupId, SetupStage } from "@/shared/core-client";

import type {
  AccountSetupState,
  CertificateFailure,
  FailedLogin,
  SetupStep,
} from "./account-setup.types";
import { applyOAuthStage, oauthCancelled } from "./oauth.logic";

// The Add Account step machine, after Thunderbird's Account Hub
// (`views/email.mjs`, `#states`, `#handleForwardAction`, `#handleBackAction`):
// email → looking-up → config-found | manual-config → password → verifying
// → success, plus a certificate prompt when the core refuses a certificate
// that may be trusted. Pure functions; the store holds the state and the
// hooks call the transport.

export const initialSetup: AccountSetupState = {
  step: { kind: "email" },
  setupId: null,
  email: "",
  realName: "",
  config: null,
  found: false,
  oauthProvider: null,
  error: null,
};

/** The email step was submitted and the core started setup `setupId`. */
export function lookupStarted(
  state: AccountSetupState,
  input: { email: string; realName: string; setupId: SetupId },
): AccountSetupState {
  if (state.step.kind !== "email") return state;
  const { email, realName, setupId } = input;
  return {
    ...initialSetup,
    ...{ email, realName, setupId },
    step: { kind: "looking-up", probe: null },
  };
}

function isOverridableCertificate(failed: FailedLogin): failed is FailedLogin<CertificateFailure> {
  return failed.failure.kind === "certificate" && failed.failure.overridable;
}

/** The step a failed login leads to: the certificate prompt, or the password with an error. */
function afterFailure(failed: FailedLogin): SetupStep {
  if (isOverridableCertificate(failed)) return { kind: "certificate", failed };
  return { kind: "password", failed };
}

/** Lookup stages only move a running lookup; login stages only a running login. */
function lookupStep(step: SetupStep, stage: SetupStage): SetupStep | null {
  if (step.kind !== "looking-up") return null;
  switch (stage.kind) {
    case "lookingUp":
      return { kind: "looking-up", probe: null };
    case "guessing":
      return { kind: "looking-up", probe: { host: stage.host, port: stage.port } };
    case "found":
      return { kind: "config-found" };
    case "notFound":
      return { kind: "manual-config" };
    default:
      return null;
  }
}

// ANCHOR: apply_stage
/**
 * Follows the core's `AccountSetupProgress` for this setup. Stages of
 * another setup, or that don't fit the current step (a late `guessing`
 * after a cancel), are ignored.
 */
export function applyStage(
  state: AccountSetupState,
  setupId: SetupId,
  stage: SetupStage,
): AccountSetupState {
  if (setupId !== state.setupId) return state;
  if (state.step.kind === "oauth-waiting") return applyOAuthStage(state, stage, Date.now());
  const fromLookup = lookupStep(state.step, stage);
  if (fromLookup) return { ...state, step: fromLookup, found: stage.kind === "found" };
  if (stage.kind !== "failed") return state;
  if (state.step.kind === "verifying" || isLateFailure(state)) {
    const { role, failure } = stage;
    return { ...state, error: null, step: afterFailure({ role, failure }) };
  }
  return state;
}
// ANCHOR_END: apply_stage

/**
 * The login's rejection beat its `failed` stage here (`callFailed`), so the
 * stage still replaces the generic error: Tauri doesn't order events and
 * command replies.
 */
function isLateFailure(state: AccountSetupState): boolean {
  return state.step.kind === "password" && state.step.failed === null && state.error !== null;
}

/** What the lookup found (or `null`), read once `found` or `notFound` arrived. */
export function configLoaded(
  state: AccountSetupState,
  config: AccountConfig | null,
): AccountSetupState {
  return { ...state, config };
}

/** "Configure manually" on the found card (`edit-configuration`). */
export function editManually(state: AccountSetupState): AccountSetupState {
  if (state.step.kind !== "config-found") return state;
  return { ...state, step: { kind: "manual-config" } };
}

/** The manual form changed the config; it is sent as `edited` when verifying. */
export function configEdited(state: AccountSetupState, config: AccountConfig): AccountSetupState {
  return { ...state, config: { ...config, source: { kind: "user" } } };
}

/** Continue from the found card or the manual form, once there is a config. */
export function continueToPassword(state: AccountSetupState): AccountSetupState {
  const { kind } = state.step;
  if ((kind !== "config-found" && kind !== "manual-config") || !state.config) return state;
  return { ...state, step: { kind: "password", failed: null } };
}

/** The password was submitted, or a certificate trusted: the core signs in again. */
export function verifyStarted(state: AccountSetupState): AccountSetupState {
  const { kind } = state.step;
  if (kind !== "password" && kind !== "certificate") return state;
  return { ...state, error: null, step: { kind: "verifying" } };
}

/** The login call itself failed without a stage (e.g. the transport broke). */
export function verifyFailed(state: AccountSetupState, failed: FailedLogin): AccountSetupState {
  if (state.step.kind !== "verifying") return state;
  return { ...state, step: afterFailure(failed) };
}

/** The certificate was not trusted: back to the password step, still failing. */
export function certificateDeclined(state: AccountSetupState): AccountSetupState {
  if (state.step.kind !== "certificate") return state;
  return { ...state, step: { kind: "password", failed: state.step.failed } };
}

// ANCHOR: edit_server_settings
/**
 * "Edit server settings" in a failed sign-in's error box: the manual form
 * with the config as it was tried, so the user changes only what's wrong.
 * Back from there returns as usual (to the found card, if one was found).
 */
export function editServerSettings(state: AccountSetupState): AccountSetupState {
  if (state.step.kind !== "password" || !state.config) return state;
  return { ...state, error: null, step: { kind: "manual-config" } };
}
// ANCHOR_END: edit_server_settings

/** The account was saved (`finish_setup`). The setup is over. */
export function finished(state: AccountSetupState, accountId: AccountId): AccountSetupState {
  // The password flow saves from "verifying", a browser sign-in from its waiting screen.
  if (state.step.kind !== "verifying" && state.step.kind !== "oauth-waiting") return state;
  return { ...state, setupId: null, step: { kind: "success", accountId } };
}

// ANCHOR: previous_step
/**
 * The Back button (`previousStep` in `#states`). Going back to the email
 * step abandons the setup; nothing goes back from verifying or success.
 */
export function back(state: AccountSetupState): AccountSetupState {
  switch (state.step.kind) {
    case "looking-up":
      // Back from a re-test returns to the form it started from.
      if (state.config) return { ...state, step: { kind: "manual-config" } };
      return { ...initialSetup, email: state.email, realName: state.realName };
    case "config-found":
      return { ...initialSetup, email: state.email, realName: state.realName };
    case "manual-config":
      if (state.found) return { ...state, step: { kind: "config-found" } };
      return { ...initialSetup, email: state.email, realName: state.realName };
    case "password":
      return { ...state, step: { kind: state.found ? "config-found" : "manual-config" } };
    case "certificate":
      return certificateDeclined(state);
    case "oauth-waiting":
      return oauthCancelled(state);
    default:
      return state;
  }
}
// ANCHOR_END: previous_step

/** The setup `next` dropped, which the caller should cancel in the core. */
export function abandonedSetup(prev: AccountSetupState, next: AccountSetupState): SetupId | null {
  if (prev.setupId === null || next.setupId !== null) return null;
  return next.step.kind === "success" ? null : prev.setupId;
}
