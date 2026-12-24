import { describe, expect, it } from "vitest";

import type { AccountConfig, ServerConfig } from "@/shared/core-client";

import {
  chooseIncoming,
  securityLabel,
  serverAddress,
  sourceLabel,
  withPasswordSignIn,
} from "./config-found.logic";

const server = (host: string, port: number): ServerConfig => ({
  protocol: "imap",
  host,
  port,
  security: "tls",
  auth: "password",
  auth_alternatives: [],
  username: "bo@mrv.test",
});

const config = {
  incoming: server("imap.mrv.test", 993),
  incoming_alternatives: [server("mail.mrv.test", 143), server("mrv.test", 993)],
} as AccountConfig;

describe("config found labels", () => {
  it("names every source and security", () => {
    expect(sourceLabel({ kind: "isp", https: true })).toBe("from your provider");
    expect(sourceLabel({ kind: "ispdb" })).toBe("from the Thunderbird ISPDB");
    expect(sourceLabel({ kind: "mx" })).toBe("from the domain's mail server");
    expect(sourceLabel({ kind: "guess" })).toBe("by trying common settings");
    expect(securityLabel("starttls")).toBe("STARTTLS");
    expect(securityLabel("none")).toBe("Not encrypted");
    expect(serverAddress(config.incoming)).toBe("imap.mrv.test:993");
  });

  it("swaps a chosen alternative in, keeping the others in order", () => {
    const chosen = chooseIncoming(config, 2);
    expect(chosen.incoming.host).toBe("mrv.test");
    expect(chosen.incoming_alternatives.map((s) => s.host)).toEqual([
      "imap.mrv.test",
      "mail.mrv.test",
    ]);
    expect(chooseIncoming(config, 0)).toBe(config);
    expect(chooseIncoming(config, 9)).toBe(config);
  });
});

describe("withPasswordSignIn", () => {
  it("switches OAuth2 servers to a password and keeps the rest", () => {
    const oauth = { ...config.incoming, auth: "oauth2" as const };
    const switched = withPasswordSignIn({
      ...config,
      incoming: oauth,
      outgoing: { ...oauth, protocol: "smtp" },
    });
    expect(switched.incoming.auth).toBe("password");
    expect(switched.outgoing.auth).toBe("password");
    expect(switched.incoming.host).toBe(oauth.host);
    expect(switched.source).toEqual({ kind: "user" });
  });
});
