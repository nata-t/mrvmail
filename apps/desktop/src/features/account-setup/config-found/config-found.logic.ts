import type { AccountConfig, Security, ServerConfig } from "@/shared/core-client";

// The words the "Configuration found" card uses (`email-config-found.mjs`).

// ANCHOR: source_label
/** Where the config came from, finishing "Configuration found …". */
export function sourceLabel(source: AccountConfig["source"]): string {
  switch (source.kind) {
    case "isp":
      return "from your provider";
    case "ispdb":
      return "from the Thunderbird ISPDB";
    case "mx":
      return "from the domain's mail server";
    case "guess":
      return "by trying common settings";
    case "user":
      return "as you entered it";
  }
}
// ANCHOR_END: source_label

const SECURITY_LABELS: Record<Security, string> = {
  tls: "SSL/TLS",
  starttls: "STARTTLS",
  none: "Not encrypted",
};

export function securityLabel(security: Security): string {
  return SECURITY_LABELS[security];
}

/** One line for a server: `imap.example.com:993`. */
export function serverAddress(server: ServerConfig): string {
  return `${server.host}:${String(server.port)}`;
}

/** Both servers sign in through the browser (`isOauthOnly`): Phase 7. */
export function needsBrowserSignIn(config: AccountConfig): boolean {
  return config.incoming.auth === "oauth2";
}

// ANCHOR: with_password_sign_in
/** "Use an app password instead": both servers sign in with a password, nothing else changes. */
export function withPasswordSignIn(config: AccountConfig): AccountConfig {
  const password = <S extends AccountConfig["incoming"]>(server: S): S =>
    server.auth === "oauth2" ? { ...server, auth: "password" } : server;
  return {
    ...config,
    incoming: password(config.incoming),
    outgoing: password(config.outgoing),
    source: { kind: "user" },
  };
}
// ANCHOR_END: with_password_sign_in

/**
 * Picks incoming server `index` of `[incoming, ...alternatives]`; the one it
 * replaces joins the alternatives in its place (`email-config-found.mjs`).
 */
export function chooseIncoming(config: AccountConfig, index: number): AccountConfig {
  const all = [config.incoming, ...config.incoming_alternatives];
  const chosen = all[index];
  if (!chosen || index === 0) return config;
  const rest = all.filter((_, i) => i !== index);
  return { ...config, incoming: chosen, incoming_alternatives: rest };
}
