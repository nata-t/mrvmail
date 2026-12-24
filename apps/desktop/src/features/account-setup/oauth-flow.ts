import { toCoreError, type SetupId, type SetupStage, type Transport } from "@/shared/core-client";

import type { useAccountSetupStore } from "./account-setup.store";

type Store = typeof useAccountSetupStore;

/** What the waiting screen and the provider button ask for. */
export interface OAuthFlow {
  /** "Sign in with Google / Microsoft", and "Open the browser again". */
  signInWithBrowser: () => Promise<void>;
  /** Cancel on the waiting screen. */
  cancelBrowser: () => void;
}

/** Asks which provider button the found config gets. */
export function loadProvider(store: Store, transport: Transport, id: SetupId) {
  transport.accountSetupOAuthProvider(id).then(
    (provider) => {
      if (store.getState().setupId === id) store.getState().providerLoaded(provider);
    },
    () => {
      // No button then; the app-password path stays.
      if (store.getState().setupId === id) store.getState().providerLoaded(null);
    },
  );
}

// ANCHOR: finish_after_browser
/** A browser sign-in that verified saves the account at once: nothing is left to type. */
export function finishAfterBrowser(
  store: Store,
  transport: Transport,
  id: SetupId,
  stage: SetupStage,
) {
  if (stage.kind !== "verified" || store.getState().step.kind !== "oauth-waiting") return;
  transport.accountSetupFinish(id).then(
    (accountId) => {
      store.getState().finished(accountId);
    },
    (thrown: unknown) => {
      store.getState().oauthCancelled();
      store.getState().callFailed(toCoreError(thrown).message);
    },
  );
}
// ANCHOR_END: finish_after_browser

export function oauthFlow(store: Store, transport: Transport): OAuthFlow {
  return {
    signInWithBrowser: async () => {
      const { setupId, config } = store.getState();
      if (setupId === null) return;
      store.getState().oauthStarted();
      try {
        await transport.accountSetupOAuthStart(setupId, config);
      } catch (thrown) {
        store.getState().oauthCancelled();
        store.getState().callFailed(toCoreError(thrown).message);
      }
    },
    cancelBrowser: () => {
      const { setupId } = store.getState();
      store.getState().oauthCancelled();
      if (setupId !== null) transport.accountSetupOAuthCancel(setupId).catch(() => undefined);
    },
  };
}
