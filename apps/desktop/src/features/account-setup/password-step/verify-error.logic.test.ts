import { describe, expect, it } from "vitest";

import type { ServerRole, SetupFailure } from "@/shared/core-client";

import { failureCopy } from "./verify-error.logic";

const certificate = (issue: "untrusted" | "expired" | "hostMismatch"): SetupFailure => ({
  kind: "certificate",
  host: "mail.mrv.test",
  port: 993,
  issue,
  sha256: "AB",
  overridable: issue !== "hostMismatch",
});

const on = (role: ServerRole, failure: SetupFailure) => failureCopy({ role, failure });

describe("failureCopy", () => {
  const failures: SetupFailure[] = [
    { kind: "authFailed" },
    { kind: "startTlsMissing" },
    { kind: "noTlsOnPort", port: 10587 },
    { kind: "noGreeting", port: 10993 },
    { kind: "network" },
    { kind: "timeout" },
    certificate("untrusted"),
    certificate("expired"),
    certificate("hostMismatch"),
  ];

  it("has a title and advice for every failure the core reports", () => {
    const titles = failures.map((failure) => on("incoming", failure).title);
    expect(new Set(titles).size).toBe(failures.length);
    for (const failure of failures) {
      expect(on("incoming", failure).body).toMatch(/\.$/);
    }
  });

  it("names the server every failure happened on", () => {
    for (const failure of failures) {
      expect(on("incoming", failure).title).toMatch(/^Incoming server \(IMAP\): /);
      expect(on("outgoing", failure).title).toMatch(/^Outgoing server \(SMTP\): /);
    }
  });

  it("names the port when the connection security doesn't fit it", () => {
    expect(on("outgoing", { kind: "noTlsOnPort", port: 10587 })).toEqual({
      title: "Outgoing server (SMTP): this port doesn't use SSL/TLS",
      body: "Port 10587 expects STARTTLS or no encryption. Change Connection security in the server settings and try again.",
    });
    const silent = on("incoming", { kind: "noGreeting", port: 10993 });
    expect(silent.body).toContain(
      "Port 10993 didn't greet, which usually means it expects SSL/TLS.",
    );
  });

  it("names the host of a refused certificate", () => {
    expect(on("incoming", certificate("hostMismatch")).body).toContain("mail.mrv.test");
    expect(on("incoming", certificate("expired")).title).toBe(
      "Incoming server (IMAP): the certificate has expired",
    );
  });

  it("doesn't blame the user", () => {
    const { title } = on("incoming", { kind: "authFailed" });
    expect(title).toBe("Incoming server (IMAP): the username or password wasn't accepted");
    expect(title).not.toMatch(/wrong|invalid|you/i);
  });
});
