import { describe, expect, it } from "vitest";

import type { SetupFailure } from "@/shared/core-client";

import { failureCopy } from "./verify-error.logic";

const certificate = (issue: "untrusted" | "expired" | "hostMismatch"): SetupFailure => ({
  kind: "certificate",
  host: "mail.mrv.test",
  port: 993,
  issue,
  sha256: "AB",
  overridable: issue !== "hostMismatch",
});

describe("failureCopy", () => {
  it("has a title and advice for every failure the core reports", () => {
    const failures: SetupFailure[] = [
      { kind: "authFailed" },
      { kind: "startTlsMissing" },
      { kind: "network" },
      { kind: "timeout" },
      { kind: "noTlsOnPort", port: 10587 },
      { kind: "noGreeting", port: 10993 },
      certificate("untrusted"),
      certificate("expired"),
      certificate("hostMismatch"),
    ];
    const titles = failures.map((failure) => failureCopy(failure).title);
    expect(new Set(titles).size).toBe(failures.length);
    for (const failure of failures) {
      expect(failureCopy(failure).body).toMatch(/\.$/);
    }
  });

  it("names the host of a refused certificate", () => {
    expect(failureCopy(certificate("hostMismatch")).body).toContain("mail.mrv.test");
    expect(failureCopy(certificate("expired")).title).toBe("The server's certificate has expired");
  });

  it("names the port when the connection security doesn't fit it", () => {
    const copy = failureCopy({ kind: "noTlsOnPort", port: 10587 });
    expect(copy.title).toBe("This port doesn't use SSL/TLS");
    expect(copy.body).toContain("Port 10587 expects STARTTLS");
    expect(failureCopy({ kind: "noGreeting", port: 10993 }).body).toContain("port 10993");
  });

  it("doesn't blame the user", () => {
    const { title } = failureCopy({ kind: "authFailed" });
    expect(title).toBe("The username or password wasn't accepted");
    expect(title).not.toMatch(/wrong|invalid|you/i);
  });
});
