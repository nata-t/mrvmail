import { useEffect, useMemo, useState } from "react";

import {
  toCoreError,
  type AccountConfig,
  useCoreEvent,
  useTransport,
  type SetupId,
  type SetupStage,
  type Transport,
} from "@/shared/core-client";

import { abandonedSetup } from "./account-setup.logic";
import { useAccountSetupStore } from "./account-setup.store";
import { finishAfterBrowser, loadProvider, oauthFlow, type OAuthFlow } from "./oauth-flow";

/** What the step screens ask for; each call talks to the core and moves the store. */
export interface SetupFlow extends OAuthFlow {
  start: (input: { email: string; realName: string }) => Promise<void>;
  back: () => void;
  /** "Re-test" on the manual form: guessing again from what was typed. */
  retest: (partial: AccountConfig) => Promise<void>;
  verify: (password: string) => Promise<void>;
  trustCertificate: () => Promise<void>;
}

type Store = typeof useAccountSetupStore;
/** What the flow remembers between calls, outside React state. */
interface FlowMemory {
  /** Stages that arrived before `accountSetupStart` resolved, by setup. */
  early: Map<SetupId, SetupStage[]>;
  /** The last password, to sign in again after a certificate is trusted. */
  password: string;
}

function failed(store: Store, thrown: unknown) {
  store.getState().callFailed(toCoreError(thrown).message);
}

/** One stage of the store's setup; a found config is fetched at once. */
function follow(store: Store, transport: Transport, id: SetupId, stage: SetupStage) {
  finishAfterBrowser(store, transport, id, stage);
  store.getState().applyStage(id, stage);
  if (stage.kind !== "found") return;
  loadProvider(store, transport, id);
  transport.accountSetupConfig(id).then(
    (config) => {
      if (store.getState().setupId === id) store.getState().configLoaded(config);
    },
    (thrown: unknown) => {
      failed(store, thrown);
    },
  );
}

/** Signs in with `password`, then saves the account (`finish_setup`). */
async function signIn(store: Store, transport: Transport, password: string) {
  const { setupId, config } = store.getState();
  if (setupId === null) return;
  store.getState().verifyStarted();
  try {
    await transport.accountSetupVerify(setupId, config, password);
    store.getState().finished(await transport.accountSetupFinish(setupId));
  } catch (thrown) {
    // A refused login also arrives as a `failed` stage, which says more.
    if (store.getState().step.kind === "verifying") failed(store, thrown);
  }
}

/** Guesses again from the manual form's `partial` config. */
async function retest(store: Store, transport: Transport, partial: AccountConfig) {
  const { setupId } = store.getState();
  if (setupId === null) return;
  store.getState().retestStarted(partial);
  try {
    await transport.accountSetupRetest(setupId, { ...partial, source: { kind: "user" } });
  } catch (thrown) {
    failed(store, thrown);
  }
}

/** Trusts the refused certificate, then signs in again with the same password. */
async function trust(store: Store, transport: Transport, password: string) {
  const { setupId, step } = store.getState();
  if (setupId === null || step.kind !== "certificate") return;
  try {
    await transport.accountSetupTrustCertificate(setupId, step.failed.failure.sha256);
  } catch (thrown) {
    store.getState().certificateDeclined();
    failed(store, thrown);
    return;
  }
  await signIn(store, transport, password);
}

function flowFor(store: Store, transport: Transport, memory: FlowMemory): SetupFlow {
  return {
    start: async ({ email, realName }) => {
      try {
        const setupId = await transport.accountSetupStart(email, realName);
        store.getState().lookupStarted({ email, realName, setupId });
        for (const stage of memory.early.get(setupId) ?? []) {
          follow(store, transport, setupId, stage);
        }
        memory.early.clear();
      } catch (thrown) {
        failed(store, thrown);
      }
    },
    back: () => {
      const before = store.getState();
      store.getState().back();
      const abandoned = abandonedSetup(before, store.getState());
      if (abandoned !== null) transport.accountSetupCancel(abandoned).catch(() => undefined);
    },
    retest: (partial) => retest(store, transport, partial),
    verify: (password) => {
      memory.password = password;
      return signIn(store, transport, password);
    },
    trustCertificate: () => trust(store, transport, memory.password),
    ...oauthFlow(store, transport),
  };
}

// ANCHOR: use_setup_flow
/**
 * Drives the Add Account flow for the tab's lifetime: follows the core's
 * `AccountSetupProgress` for the current setup, and cancels the setup and
 * starts over when the tab closes. The password stays in this hook only,
 * to sign in again after a certificate is trusted.
 */
export function useSetupFlow(store: Store = useAccountSetupStore): SetupFlow {
  const transport = useTransport();
  const [memory] = useState<FlowMemory>(() => ({ early: new Map(), password: "" }));
  useCoreEvent("AccountSetupProgress", ({ setup_id: id, stage }) => {
    if (store.getState().setupId === id) {
      follow(store, transport, id, stage);
      return;
    }
    memory.early.set(id, [...(memory.early.get(id) ?? []), stage]);
  });
  useEffect(
    () => () => {
      const { setupId, reset } = store.getState();
      if (setupId !== null) transport.accountSetupCancel(setupId).catch(() => undefined);
      reset();
    },
    [store, transport],
  );
  return useMemo(() => flowFor(store, transport, memory), [store, transport, memory]);
}
// ANCHOR_END: use_setup_flow
