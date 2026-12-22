import type { AccountConfig, ServerConfig } from "@/shared/core-client";

import type { ManualConfigValues, ServerFieldValues } from "./manual-config.schema";

// The manual form and AccountConfig, both ways (`email-manual-incoming-form.mjs`).

function fieldsOf(server: ServerConfig | undefined, email: string): ServerFieldValues {
  if (!server) return { host: "", port: "", security: "tls", auth: "password", username: email };
  const { host, security, auth, username } = server;
  return { host, port: server.port === 0 ? "" : String(server.port), security, auth, username };
}

/** The form's first values: the config so far, or empty fields with the address as username. */
export function formValuesOf(config: AccountConfig | null, email: string): ManualConfigValues {
  return {
    incoming: fieldsOf(config?.incoming, email),
    outgoing: fieldsOf(config?.outgoing, email),
  };
}

function serverOf(fields: ServerFieldValues, protocol: ServerConfig["protocol"]): ServerConfig {
  return {
    protocol,
    host: fields.host.trim(),
    // An empty port is 0: "detect" for a re-test (6.4.7).
    port: fields.port.trim() === "" ? 0 : Number(fields.port),
    security: fields.security,
    auth: fields.auth,
    auth_alternatives: [],
    username: fields.username.trim(),
  };
}

// ANCHOR: config_of
/** What the user typed, as the config the core re-tests or verifies. */
export function configOf(
  values: ManualConfigValues,
  identity: { email: string; realName: string },
): AccountConfig {
  const domain = identity.email.split("@")[1] ?? "";
  return {
    incoming: serverOf(values.incoming, "imap"),
    incoming_alternatives: [],
    outgoing: serverOf(values.outgoing, "smtp"),
    outgoing_alternatives: [],
    identity: { real_name: identity.realName, email: identity.email },
    source: { kind: "user" },
    display_name: domain,
    domains: [domain],
  };
}
// ANCHOR_END: config_of

/** Every field a login needs is filled (`isComplete`); otherwise only Re-test helps. */
export function isComplete(values: ManualConfigValues): boolean {
  return [values.incoming, values.outgoing].every(
    (side) => side.host.trim() !== "" && side.port.trim() !== "" && side.username.trim() !== "",
  );
}
