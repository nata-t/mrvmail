import type { OAuthProvider, SetupStage } from "@/shared/core-client";

import type { AccountSetupState, OAuthWaitingStep } from "./account-setup.types";
import { withPasswordSignIn } from "./config-found/config-found.logic";

/** The provider button for the found config (`accountSetupOAuthProvider`). */
export function providerLoaded(
  state: AccountSetupState,
  provider: OAuthProvider | null,
): AccountSetupState {
  return { ...state, oauthProvider: provider };
}

/** "Sign in with Google": the waiting screen, until the core's first stage says more. */
export function oauthStarted(state: AccountSetupState, now: number): AccountSetupState {
  if (state.oauthProvider === null) return state;
  const step: OAuthWaitingStep = {
    kind: "oauth-waiting",
    provider: state.oauthProvider,
    reopenAt: now,
    verifying: false,
    issue: null,
  };
  return { ...state, error: null, step };
}

// ANCHOR: apply_oauth_stage
/**
 * Follows a browser sign-in: `waitingForBrowser` (re)starts the wait and its
 * cooldown, `verifying` means the browser came back, and `oAuthFailed` or a
 * `failed` login show inline on the same screen.
 */
export function applyOAuthStage(
  state: AccountSetupState,
  stage: SetupStage,
  now: number,
): AccountSetupState {
  if (state.step.kind !== "oauth-waiting") return state;
  const step = state.step;
  switch (stage.kind) {
    case "waitingForBrowser":
      return {
        ...state,
        step: {
          ...step,
          provider: stage.provider,
          reopenAt: now + stage.reopen_after_ms,
          verifying: false,
          issue: null,
        },
      };
    case "verifying":
      return { ...state, step: { ...step, verifying: true, issue: null } };
    case "oAuthFailed":
      return {
        ...state,
        step: { ...step, verifying: false, issue: { kind: "browser", failure: stage.failure } },
      };
    case "failed": {
      const failed = { role: stage.role, failure: stage.failure };
      return { ...state, step: { ...step, verifying: false, issue: { kind: "login", failed } } };
    }
    default:
      return state;
  }
}
// ANCHOR_END: apply_oauth_stage

/** Cancel or Back from the waiting screen: the config card again. */
export function oauthCancelled(state: AccountSetupState): AccountSetupState {
  if (state.step.kind !== "oauth-waiting") return state;
  return { ...state, step: { kind: "config-found" } };
}

/** "Use an app password instead" on the found card: the password step, signing in with a password. */
export function appPasswordChosen(state: AccountSetupState): AccountSetupState {
  if (state.step.kind !== "config-found" || !state.config) return state;
  return {
    ...state,
    config: withPasswordSignIn(state.config),
    error: null,
    step: { kind: "password", failed: null },
  };
}
