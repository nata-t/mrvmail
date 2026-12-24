import type { AccountConfig, OAuthProvider, ServerConfig, SetupStage } from "./bindings";

/*
 * How MockTransport's Add Account flow answers, picked by what the user
 * types (browser mode, component tests and e2e/account-setup.spec.ts):
 *
 * - `<anyone>@example.invalid` (e.g. `nobody@example.invalid`): the lookup
 *   finds nothing, guessing probes a few hosts, then `notFound` (manual form).
 * - `<anyone>@gmail.com` (or `@outlook.com`, `@hotmail.com`): an `OAuth2`
 *   config with a "Sign in with Google/Microsoft" button; the browser
 *   sign-in verifies, or `denied@…` gets "access denied".
 * - `selfsigned@<domain>` (e.g. `selfsigned@mrv.test`): found; the first
 *   verify is refused for an untrusted, overridable certificate whose
 *   fingerprint is `MOCK_CERT_SHA256`. Trusting it lets the next verify pass.
 * - the password `wrong`, with any address: the incoming server refuses
 *   the login (`authFailed`).
 * - any other address (e.g. `found@mrv.test`): found in the ISPDB, with
 *   `mail.<domain>` over TLS for both servers.
 * - Re-test on the manual form: typed hosts are "found" (port 0 becomes
 *   993/465 over TLS); an empty host is guessed as `mail.<domain>`, except
 *   for `example.invalid`, which still finds nothing.
 */
export const MOCK_NOT_FOUND_DOMAIN = "example.invalid";
export const MOCK_SELF_SIGNED_USER = "selfsigned";
export const MOCK_WRONG_PASSWORD = "wrong";
/** A provider address with this user name gets "access denied" from the browser. */
export const MOCK_DENIED_USER = "denied";

/** The browser sign-in each provider domain gets, as `OAuth2Providers` maps them. */
const MOCK_OAUTH_DOMAINS: Record<string, OAuthProvider> = {
  "gmail.com": "google",
  "googlemail.com": "google",
  "outlook.com": "microsoft",
  "hotmail.com": "microsoft",
};

/** The provider whose button an address's config shows, if any. */
export function mockOAuthProvider(email: string): OAuthProvider | null {
  return MOCK_OAUTH_DOMAINS[email.split("@")[1]?.toLowerCase() ?? ""] ?? null;
}
/** The self-signed certificate's SHA-256, as the core prints a `Fingerprint`. */
export const MOCK_CERT_SHA256 = Array.from({ length: 32 }, (_, i) =>
  ((i * 37 + 11) % 256).toString(16).toUpperCase().padStart(2, "0"),
).join(":");

/** Which scripted flow an address gets. */
export type MockSetupScript = "found" | "notFound" | "selfSigned";

export function mockSetupScript(email: string): MockSetupScript {
  const [user = "", domain = ""] = email.toLowerCase().split("@");
  if (domain === MOCK_NOT_FOUND_DOMAIN) return "notFound";
  if (user === MOCK_SELF_SIGNED_USER) return "selfSigned";
  return "found";
}

function mockServer(protocol: ServerConfig["protocol"], domain: string, email: string) {
  const server: ServerConfig = {
    protocol,
    host: mockOAuthProvider(email) ? `${protocol}.${domain}` : `mail.${domain}`,
    port: protocol === "imap" ? 993 : 465,
    security: "tls",
    auth: mockOAuthProvider(email) ? "oauth2" : "password",
    auth_alternatives: [],
    username: email,
  };
  return server;
}

/** The config "found in the ISPDB" for `email`, placeholders already replaced. */
export function mockFoundConfig(email: string, realName: string): AccountConfig {
  const domain = email.split("@")[1] ?? "";
  return {
    incoming: mockServer("imap", domain, email),
    incoming_alternatives: [],
    outgoing: mockServer("smtp", domain, email),
    outgoing_alternatives: [],
    identity: { real_name: realName, email },
    source: { kind: "ispdb" },
    display_name: domain,
    domains: [domain],
  };
}

/** The stages a lookup reports after `lookingUp`, in order. */
export function mockLookupStages(script: MockSetupScript, email: string): SetupStage[] {
  if (script !== "notFound") return [{ kind: "found" }];
  const domain = email.split("@")[1] ?? "";
  return [
    { kind: "guessing", host: `imap.${domain}`, port: 993 },
    { kind: "guessing", host: `mail.${domain}`, port: 993 },
    { kind: "guessing", host: `smtp.${domain}`, port: 465 },
    { kind: "notFound" },
  ];
}

/** The `failed` stage for the self-signed certificate of `config`'s incoming server. */
export function mockCertificateFailure(config: AccountConfig): SetupStage {
  return {
    kind: "failed",
    role: "incoming",
    failure: {
      kind: "certificate",
      host: config.incoming.host,
      port: config.incoming.port,
      issue: "untrusted",
      sha256: MOCK_CERT_SHA256,
      overridable: true,
    },
  };
}

/** A server after a re-test, or `null` when nothing answers for it. */
function retestedServer(script: MockSetupScript, server: ServerConfig, domain: string) {
  if (server.host === "" && script === "notFound") return null;
  const tls = server.protocol === "imap" ? 993 : 465;
  const result: ServerConfig = {
    ...server,
    host: server.host === "" ? `mail.${domain}` : server.host,
    port: server.port === 0 ? tls : server.port,
    security: server.port === 0 ? "tls" : server.security,
  };
  return result;
}

/** What a re-test of `partial` reports, and the config it ends with. */
export function mockRetest(
  script: MockSetupScript,
  partial: AccountConfig,
): { stages: SetupStage[]; config: AccountConfig | null } {
  const domain = partial.identity.email.split("@")[1] ?? "";
  const incoming = retestedServer(script, partial.incoming, domain);
  const outgoing = retestedServer(script, partial.outgoing, domain);
  const probe = partial.incoming.host === "" ? `imap.${domain}` : partial.incoming.host;
  const guessing: SetupStage = { kind: "guessing", host: probe, port: incoming?.port ?? 993 };
  if (!incoming || !outgoing) return { stages: [guessing, { kind: "notFound" }], config: null };
  const config: AccountConfig = { ...partial, incoming, outgoing, source: { kind: "guess" } };
  return { stages: [guessing, { kind: "found" }], config };
}
