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

  it("doesn't blame the user", () => {
    const { title } = failureCopy({ kind: "authFailed" });
    expect(title).toBe("The username or password wasn't accepted");
    expect(title).not.toMatch(/wrong|invalid|you/i);
  });
});
