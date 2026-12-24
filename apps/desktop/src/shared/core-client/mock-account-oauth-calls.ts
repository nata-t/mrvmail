import type { AccountConfig, SetupId } from "./bindings";
import { CoreRequestError } from "./core-error";
import type { MockSetups } from "./mock-account-setup-calls";
import { MOCK_DENIED_USER, mockOAuthProvider } from "./mock-account-setup.fixtures";
import type { Transport } from "./transport";

export type OAuthCalls = Pick<
  Transport,
  "accountSetupOAuthProvider" | "accountSetupOAuthStart" | "accountSetupOAuthCancel"
>;

/** The cooldown the core reports with `waitingForBrowser` (`COOLDOWN_MS`). */
const REOPEN_AFTER_MS = 3000;

function later<T>(fn: () => T): Promise<T> {
  return Promise.resolve().then(fn);
}

/** The scripted browser sign-in: "waiting", then verified, or "access denied". */
async function playSignIn(state: MockSetups, id: SetupId, run: number) {
  const setup = state.known(id);
  const live = () => state.setups.get(id)?.oauthRun === run;
  await state.pause();
  if (!live()) return;
  if (setup.email.toLowerCase().startsWith(`${MOCK_DENIED_USER}@`)) {
    state.report(id, { kind: "oAuthFailed", failure: { kind: "denied" } });
    return;
  }
  state.report(id, { kind: "verifying" });
  await state.pause();
  if (!live()) return;
  setup.verified = true;
  state.report(id, { kind: "verified" });
}

function start(state: MockSetups, id: SetupId, edited: AccountConfig | null) {
  const setup = state.known(id);
  if (edited) setup.config = edited;
  setup.verified = false;
  const provider = mockOAuthProvider(setup.email);
  if (setup.config?.incoming.auth !== "oauth2" || !provider) {
    throw new CoreRequestError({
      kind: "InvalidInput",
      message: "sign-in with this provider isn't set up",
    });
  }
  setup.oauthRun = (setup.oauthRun ?? 0) + 1;
  state.report(id, { kind: "waitingForBrowser", provider, reopen_after_ms: REOPEN_AFTER_MS });
  void playSignIn(state, id, setup.oauthRun);
}

// ANCHOR: mock_oauth_calls
/** "Sign in with Google / Microsoft" played from fixtures (`gmail.com`, `outlook.com`, …). */
export function oauthCalls(state: MockSetups): OAuthCalls {
  return {
    accountSetupOAuthProvider: (id) =>
      later(() => {
        const setup = state.known(id);
        return setup.config?.incoming.auth === "oauth2" ? mockOAuthProvider(setup.email) : null;
      }),
    accountSetupOAuthStart: (id, edited) =>
      later(() => {
        start(state, id, edited);
      }),
    accountSetupOAuthCancel: (id) =>
      later(() => {
        const setup = state.known(id);
        setup.oauthRun = (setup.oauthRun ?? 0) + 1;
      }),
  };
}
// ANCHOR_END: mock_oauth_calls
