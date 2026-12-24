import type {
  AccountConfig,
  AccountSummary,
  CoreEventPayload,
  SetupId,
  SetupStage,
} from "./bindings";
import { CoreRequestError } from "./core-error";
import {
  MOCK_CERT_SHA256,
  MOCK_WRONG_PASSWORD,
  mockCertificateFailure,
  mockFoundConfig,
  mockLookupStages,
  mockRetest,
  mockSetupScript,
  type MockSetupScript,
} from "./mock-account-setup.fixtures";
import { oauthCalls } from "./mock-account-oauth-calls";
import type { Transport } from "./transport";

type AccountCalls = Pick<
  Transport,
  | "accountsList"
  | "accountSetupStart"
  | "accountSetupCancel"
  | "accountSetupConfig"
  | "accountSetupRetest"
  | "accountSetupVerify"
  | "accountSetupTrustCertificate"
  | "accountSetupFinish"
  | "accountSetupOAuthProvider"
  | "accountSetupOAuthStart"
  | "accountSetupOAuthCancel"
>;

export interface MockAccountOptions {
  /** The live account list, shared with the settings calls; a finished setup adds one. */
  accounts: AccountSummary[];
  emit: (event: CoreEventPayload) => void;
  /** The pause before each scripted stage; browser mode slows down so the steps show. */
  stepMs: number;
}

export interface MockSetup {
  email: string;
  script: MockSetupScript;
  config: AccountConfig | null;
  /** The certificate failed and hasn't been trusted yet. */
  certPending: boolean;
  certTrusted: boolean;
  verified: boolean;
  /** Bumped by each browser sign-in start or cancel; a stale run goes quiet. */
  oauthRun?: number;
}

/** Rejects as the core would: these are all `InvalidInput` there. */
function invalid(message: string): never {
  throw new CoreRequestError({ kind: "InvalidInput", message });
}

function isComplete(config: AccountConfig): boolean {
  return [config.incoming, config.outgoing].every(
    (server) => server.host !== "" && server.port !== 0 && server.username !== "",
  );
}

/** The stage a verification ends with for this setup and password. */
function verifyOutcome(setup: MockSetup, config: AccountConfig, password: string): SetupStage {
  if (setup.script === "selfSigned" && !setup.certTrusted) return mockCertificateFailure(config);
  if (password === MOCK_WRONG_PASSWORD) {
    return { kind: "failed", role: "incoming", failure: { kind: "authFailed" } };
  }
  return { kind: "verified" };
}

/** What the lookup half and the verify half share. */
export interface MockSetups {
  setups: Map<SetupId, MockSetup>;
  options: MockAccountOptions;
  report: (id: SetupId, stage: SetupStage) => void;
  pause: () => Promise<void>;
  known: (id: SetupId) => MockSetup;
}

/** Runs `fn` on a later tick, so a throw becomes a rejected promise. */
function later<T>(fn: () => T): Promise<T> {
  return Promise.resolve().then(fn);
}

function newSetup(email: string): MockSetup {
  return {
    email,
    script: mockSetupScript(email),
    config: null,
    certPending: false,
    certTrusted: false,
    verified: false,
  };
}

/** Plays `lookingUp`, then the script's stages; a cancelled setup goes quiet. */
async function playLookup(state: MockSetups, id: SetupId, realName: string) {
  const setup = state.setups.get(id);
  if (!setup) return;
  state.report(id, { kind: "lookingUp" });
  for (const stage of mockLookupStages(setup.script, setup.email)) {
    await state.pause();
    if (!state.setups.has(id)) return;
    if (stage.kind === "found") setup.config = mockFoundConfig(setup.email, realName);
    state.report(id, stage);
  }
}

/** Plays a re-test of the manual form's `partial` config. */
async function playRetest(state: MockSetups, id: SetupId, partial: AccountConfig) {
  const setup = state.known(id);
  const { stages, config } = mockRetest(setup.script, partial);
  setup.config = partial;
  state.report(id, { kind: "lookingUp" });
  for (const stage of stages) {
    await state.pause();
    if (!state.setups.has(id)) return;
    if (stage.kind === "found") setup.config = config;
    state.report(id, stage);
  }
}

type LookupCalls = Pick<
  AccountCalls,
  "accountSetupStart" | "accountSetupCancel" | "accountSetupConfig" | "accountSetupRetest"
>;

function lookupCalls(state: MockSetups): LookupCalls {
  let nextId = 1;
  return {
    accountSetupStart: (email, realName) =>
      later(() => {
        const [address, name] = [email.trim(), realName.trim()];
        if (!/^[^@\s]+@[^@\s]+$/.test(address)) invalid(`not an email address: "${address}"`);
        if (name === "") invalid("the name is empty");
        const id = nextId++;
        state.setups.set(id, newSetup(address));
        void state.pause().then(() => playLookup(state, id, name));
        return id;
      }),
    accountSetupCancel: (id) =>
      later(() => {
        state.known(id);
        state.setups.delete(id);
      }),
    accountSetupConfig: (id) => later(() => state.known(id).config),
    accountSetupRetest: (id, partial) =>
      later(() => {
        state.known(id).verified = false;
        void playRetest(state, id, partial);
      }),
  };
}

async function verify(
  state: MockSetups,
  id: SetupId,
  edited: AccountConfig | null,
  password: string,
) {
  const setup = state.known(id);
  if (edited) setup.config = edited;
  setup.verified = false;
  const config = setup.config;
  if (!config || !isComplete(config)) invalid("the server settings are incomplete");
  state.report(id, { kind: "verifying" });
  await state.pause();
  const outcome = verifyOutcome(setup, config, password);
  state.report(id, outcome);
  if (outcome.kind === "failed") {
    setup.certPending = outcome.failure.kind === "certificate";
    invalid(`Incoming server: ${outcome.failure.kind}`);
  }
  setup.verified = true;
  return config;
}

function finish(state: MockSetups, id: SetupId) {
  const setup = state.known(id);
  const { accounts, emit } = state.options;
  if (!setup.verified) invalid("the account's logins haven't been verified");
  if (accounts.some((a) => a.email === setup.email)) invalid("this account already exists");
  const accountId = Math.max(0, ...accounts.map((a) => a.id)) + 1;
  const { email } = setup;
  accounts.push({ id: accountId, kind: "imap", display_name: email, email });
  state.setups.delete(id);
  emit({ kind: "AccountsChanged" });
  return accountId;
}

// ANCHOR: mock_account_setup
/**
 * The account list, and the Add Account flow played from fixtures (see
 * `mock-account-setup.fixtures.ts`); a finished setup joins the list.
 */
export function accountCalls(options: MockAccountOptions): AccountCalls {
  const setups = new Map<SetupId, MockSetup>();
  // Shared with the settings calls: a finished setup joins the list, a removal leaves it.
  const accounts = options.accounts;
  const state: MockSetups = {
    setups,
    options,
    report: (id, stage) => {
      options.emit({ kind: "AccountSetupProgress", setup_id: id, stage });
    },
    pause: () => new Promise((resolve) => setTimeout(resolve, options.stepMs)),
    known: (id) => setups.get(id) ?? invalid(`no account setup SetupId(${String(id)})`),
  };
  return {
    accountsList: () => later(() => accounts.map((account) => ({ ...account }))),
    ...lookupCalls(state),
    accountSetupVerify: (id, edited, password) =>
      Promise.resolve().then(() => verify(state, id, edited, password)),
    accountSetupTrustCertificate: (id, sha256) =>
      later(() => {
        const setup = state.known(id);
        if (!setup.certPending || sha256 !== MOCK_CERT_SHA256) {
          invalid("this certificate can't be trusted");
        }
        setup.certPending = false;
        setup.certTrusted = true;
      }),
    accountSetupFinish: (id) => later(() => finish(state, id)),
    ...oauthCalls(state),
  };
}
// ANCHOR_END: mock_account_setup
