import type { AccountConfig, ServerConfig } from "@/shared/core-client";

import type { ManualConfigValues, ServerFieldValues, ServerSide } from "./manual-config.schema";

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

// ANCHOR: port_security_sync
// Port and Connection security keep each other plausible, as Thunderbird's
// manual forms do (`#adjustSSLToPort`, `#adjustPortToSSLAndProtocol` in
// `email-manual-incoming-form.mjs` and `email-manual-outgoing-form.mjs`).
// Only the standard ports move anything; a port like 10587 is left alone.

/** `standardPorts` in `AccountCreationUtils.sys.mjs`. */
const STANDARD_PORTS = new Set([143, 993, 110, 995, 587, 25, 465, 443]);

type Security = ServerFieldValues["security"];

function standardPort(port: string): number | null {
  const number = Number(port.trim());
  return port.trim() !== "" && STANDARD_PORTS.has(number) ? number : null;
}

/**
 * The security after the user typed `port`: changed only when the old one
 * can't work there (993 and 465 are implicit TLS; 143, 587 and 25 aren't).
 */
export function securityForPort(side: ServerSide, port: string, security: Security): Security {
  const typed = standardPort(port);
  const implicitTls = side === "incoming" ? 993 : 465;
  if (typed === implicitTls) return "tls";
  const plainPorts = side === "incoming" ? [143] : [587, 25];
  if (typed !== null && plainPorts.includes(typed) && security === "tls") return "starttls";
  return security;
}

/**
 * The port after the user chose `security`: the standard one for it, unless
 * the user typed a non-standard port. An empty ("Auto") port is filled too.
 */
export function portForSecurity(side: ServerSide, port: string, security: Security): string {
  if (port.trim() !== "" && standardPort(port) === null) return port;
  if (side === "incoming") return security === "tls" ? "993" : "143";
  if (security === "tls") return "465";
  if (security === "starttls" && (port.trim() === "" || port.trim() === "465")) return "587";
  return port;
}
// ANCHOR_END: port_security_sync
