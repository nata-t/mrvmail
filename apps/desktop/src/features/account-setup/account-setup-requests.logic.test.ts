import { describe, expect, it } from "vitest";

import type { AccountConfig, SetupFailure } from "@/shared/core-client";

import {
  applyStage,
  back,
  configEdited,
  initialSetup,
  lookupStarted,
  continueToPassword,
  verifyStarted,
} from "./account-setup.logic";
import { callFailed, retestStarted } from "./account-setup-requests.logic";

const config = {
  incoming: { host: "in.mrv.test", port: 0 },
  outgoing: { host: "out.mrv.test", port: 0 },
  source: { kind: "guess" },
} as unknown as AccountConfig;

const notFound = applyStage(
  lookupStarted(initialSetup, { email: "bo@mrv.test", realName: "Bo", setupId: 3 }),
  3,
  { kind: "notFound" },
);
const verifying = verifyStarted(continueToPassword(configEdited(notFound, config)));

describe("account setup: failed calls", () => {
  it("returns a failed save to the password step with the message", () => {
    const failed = callFailed(verifying, "this account already exists");
    expect(failed).toMatchObject({
      step: { kind: "password", failed: null },
      error: "this account already exists",
    });
    expect(verifyStarted(failed).error).toBeNull();
  });

  it("lets a late failed stage replace the generic message", () => {
    const failure: SetupFailure = { kind: "authFailed" };
    const failed = callFailed(verifying, "Incoming server: authFailed");
    const late = applyStage(failed, 3, { kind: "failed", role: "incoming", failure });
    expect(late).toMatchObject({
      step: { kind: "password", failed: { role: "incoming", failure } },
      error: null,
    });
  });

  it("keeps the step and shows the message elsewhere", () => {
    expect(callFailed(initialSetup, "not an email address")).toMatchObject({
      step: { kind: "email" },
      error: "not an email address",
    });
  });
});

describe("account setup: re-test", () => {
  it("looks up again from the typed config, marked as the user's", () => {
    const retesting = retestStarted(notFound, config);
    expect(retesting).toMatchObject({
      step: { kind: "looking-up", probe: null },
      config: { source: { kind: "user" } },
      setupId: 3,
    });
    expect(applyStage(retesting, 3, { kind: "found" })).toMatchObject({
      step: { kind: "config-found" },
      found: true,
    });
  });

  it("goes back to the form, and a failed re-test returns to it too", () => {
    const retesting = retestStarted(notFound, config);
    expect(back(retesting).step.kind).toBe("manual-config");
    expect(callFailed(retesting, "no").step.kind).toBe("manual-config");
  });

  it("only re-tests from the manual form of a running setup", () => {
    expect(retestStarted(initialSetup, config)).toBe(initialSetup);
  });
});
