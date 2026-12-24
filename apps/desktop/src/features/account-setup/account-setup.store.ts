import { create } from "zustand";

import type {
  AccountConfig,
  AccountId,
  OAuthProvider,
  SetupId,
  SetupStage,
} from "@/shared/core-client";

import {
  applyStage,
  back,
  certificateDeclined,
  configEdited,
  configLoaded,
  continueToPassword,
  editManually,
  editServerSettings,
  finished,
  initialSetup,
  lookupStarted,
  verifyFailed,
  verifyStarted,
} from "./account-setup.logic";
import { callFailed, retestStarted } from "./account-setup-requests.logic";
import type { AccountSetupState, FailedLogin } from "./account-setup.types";
import { appPasswordChosen, oauthCancelled, oauthStarted, providerLoaded } from "./oauth.logic";

export interface AccountSetupActions {
  lookupStarted: (input: { email: string; realName: string; setupId: SetupId }) => void;
  applyStage: (setupId: SetupId, stage: SetupStage) => void;
  configLoaded: (config: AccountConfig | null) => void;
  editManually: () => void;
  configEdited: (config: AccountConfig) => void;
  continueToPassword: () => void;
  retestStarted: (partial: AccountConfig) => void;
  verifyStarted: () => void;
  verifyFailed: (failed: FailedLogin) => void;
  certificateDeclined: () => void;
  /** "Edit server settings" after a failed sign-in: back to the manual form. */
  editServerSettings: () => void;
  finished: (accountId: AccountId) => void;
  back: () => void;
  /** A core call failed with this message and no stage (see `callFailed`). */
  callFailed: (message: string) => void;
  /** The found config's provider button (`accountSetupOAuthProvider`). */
  providerLoaded: (provider: OAuthProvider | null) => void;
  /** "Sign in with Google / Microsoft": the waiting screen. */
  oauthStarted: () => void;
  /** Cancel on the waiting screen: the config card again. */
  oauthCancelled: () => void;
  /** "Use an app password instead": the password step. */
  appPasswordChosen: () => void;
  /** Starts over at an empty email step (another account, or the tab closed). */
  reset: () => void;
}

export type AccountSetupStore = AccountSetupState & AccountSetupActions;

type Step = (change: (state: AccountSetupState) => AccountSetupState) => void;
type LookupActions = Pick<
  AccountSetupActions,
  | "lookupStarted"
  | "applyStage"
  | "configLoaded"
  | "editManually"
  | "configEdited"
  | "continueToPassword"
  | "retestStarted"
>;
type OAuthActions = Pick<
  AccountSetupActions,
  "providerLoaded" | "oauthStarted" | "oauthCancelled" | "appPasswordChosen"
>;
type LoginActions = Omit<AccountSetupActions, keyof LookupActions | keyof OAuthActions | "reset">;

/** The browser sign-in with Google or Microsoft. */
function oauthActions(step: Step): OAuthActions {
  return {
    providerLoaded: (provider) => {
      step((s) => providerLoaded(s, provider));
    },
    oauthStarted: () => {
      step((s) => oauthStarted(s, Date.now()));
    },
    oauthCancelled: () => {
      step(oauthCancelled);
    },
    appPasswordChosen: () => {
      step(appPasswordChosen);
    },
  };
}

/** From the email step to a config the user accepts. */
function lookupActions(step: Step): LookupActions {
  return {
    lookupStarted: (input) => {
      step((s) => lookupStarted(s, input));
    },
    applyStage: (setupId, stage) => {
      step((s) => applyStage(s, setupId, stage));
    },
    configLoaded: (config) => {
      step((s) => configLoaded(s, config));
    },
    editManually: () => {
      step(editManually);
    },
    configEdited: (config) => {
      step((s) => configEdited(s, config));
    },
    continueToPassword: () => {
      step(continueToPassword);
    },
    retestStarted: (partial) => {
      step((s) => retestStarted(s, partial));
    },
  };
}

/** From the password to the saved account, and Back. */
function loginActions(step: Step): LoginActions {
  return {
    verifyStarted: () => {
      step(verifyStarted);
    },
    verifyFailed: (failed) => {
      step((s) => verifyFailed(s, failed));
    },
    certificateDeclined: () => {
      step(certificateDeclined);
    },
    editServerSettings: () => {
      step(editServerSettings);
    },
    finished: (accountId) => {
      step((s) => finished(s, accountId));
    },
    back: () => {
      step(back);
    },
    callFailed: (message) => {
      step((s) => callFailed(s, message));
    },
  };
}

/** The current Add Account step. One setup tab at most, so one store. */
export const useAccountSetupStore = create<AccountSetupStore>()((set) => {
  const step: Step = (change) => {
    set((state) => change(state));
  };
  return {
    ...initialSetup,
    ...lookupActions(step),
    ...loginActions(step),
    ...oauthActions(step),
    reset: () => {
      set(initialSetup);
    },
  };
});
