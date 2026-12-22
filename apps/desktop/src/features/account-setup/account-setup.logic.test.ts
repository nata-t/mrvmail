import { describe, expect, it } from "vitest";

import type { AccountConfig, SetupFailure, SetupStage } from "@/shared/core-client";

import {
  abandonedSetup,
  applyStage,
  back,
  certificateDeclined,
  configEdited,
  configLoaded,
  continueToPassword,
  editManually,
  editServerSettings,
  finished,
  initialSetup,
  lookupStarted,
  verifyFailed,
  verifyStarted,
} from "./account-setup.logic";
import type { AccountSetupState } from "./account-setup.types";

const config: AccountConfig = {
  incoming: {
    protocol: "imap",
    host: "mail.mrv.test",
    port: 993,
    security: "tls",
    auth: "password",
    auth_alternatives: [],
    username: "bo@mrv.test",
  },
  incoming_alternatives: [],
  outgoing: {
    protocol: "smtp",
    host: "mail.mrv.test",
    port: 465,
    security: "tls",
    auth: "password",
    auth_alternatives: [],
    username: "bo@mrv.test",
  },
  outgoing_alternatives: [],
  identity: { real_name: "Bo", email: "bo@mrv.test" },
  source: { kind: "ispdb" },
  display_name: "mrv.test",
  domains: ["mrv.test"],
};

const certificate: SetupFailure = {
  kind: "certificate",
  host: "mail.mrv.test",
  port: 993,
  issue: "untrusted",
  sha256: "AB:CD",
  overridable: true,
};

/** Runs the stages of setup 7 in order. */
function stages(state: AccountSetupState, ...list: SetupStage[]): AccountSetupState {
  return list.reduce((s, stage) => applyStage(s, 7, stage), state);
}

const lookingUp = lookupStarted(initialSetup, { email: "bo@mrv.test", realName: "Bo", setupId: 7 });
const found = configLoaded(stages(lookingUp, { kind: "found" }), config);
const notFound = stages(lookingUp, { kind: "notFound" });
const atPassword = continueToPassword(found);
const verifying = verifyStarted(atPassword);

describe("account setup: lookup", () => {
  it("starts looking up for the typed address", () => {
    expect(lookingUp).toMatchObject({
      step: { kind: "looking-up", probe: null },
      setupId: 7,
      email: "bo@mrv.test",
    });
  });

  it("shows each guessed host, then the found config", () => {
    const guessing = stages(lookingUp, { kind: "guessing", host: "imap.mrv.test", port: 993 });
    expect(guessing.step).toEqual({
      kind: "looking-up",
      probe: { host: "imap.mrv.test", port: 993 },
    });
    expect(found).toMatchObject({ step: { kind: "config-found" }, found: true, config });
  });

  it("goes to the manual form when nothing is found", () => {
    expect(notFound).toMatchObject({ step: { kind: "manual-config" }, found: false });
  });

  it("ignores another setup's stages and stages that don't fit the step", () => {
    expect(applyStage(lookingUp, 8, { kind: "found" })).toBe(lookingUp);
    expect(stages(found, { kind: "guessing", host: "x", port: 1 })).toBe(found);
    expect(stages(found, { kind: "failed", role: "incoming", failure: certificate })).toBe(found);
  });

  it("only starts a lookup from the email step", () => {
    expect(lookupStarted(found, { email: "x@y", realName: "X", setupId: 9 })).toBe(found);
  });
});

describe("account setup: config and password", () => {
  it("lets the user edit a found config, marked as typed by the user", () => {
    const manual = editManually(found);
    expect(manual.step.kind).toBe("manual-config");
    const edited = configEdited(manual, { ...config, display_name: "Mine" });
    expect(edited.config).toMatchObject({ display_name: "Mine", source: { kind: "user" } });
  });

  it("continues to the password only with a config", () => {
    expect(atPassword.step).toEqual({ kind: "password", failed: null });
    expect(continueToPassword(notFound)).toBe(notFound);
    expect(continueToPassword(configEdited(notFound, config)).step.kind).toBe("password");
  });
});

describe("account setup: verifying", () => {
  it("returns to the password with the failure and its server when the login is refused", () => {
    const failure: SetupFailure = { kind: "noTlsOnPort", port: 10587 };
    const refused = stages(verifying, { kind: "failed", role: "outgoing", failure });
    expect(refused.step).toEqual({ kind: "password", failed: { role: "outgoing", failure } });
    expect(verifyStarted(refused).step.kind).toBe("verifying");
  });

  it("asks about an overridable certificate, then verifies again once trusted", () => {
    const asked = stages(verifying, { kind: "failed", role: "incoming", failure: certificate });
    const failed = { role: "incoming", failure: certificate };
    expect(asked.step).toEqual({ kind: "certificate", failed });
    expect(verifyStarted(asked).step.kind).toBe("verifying");
    expect(certificateDeclined(asked).step).toEqual({ kind: "password", failed });
  });

  it("shows a certificate that can't be trusted as a password-step error", () => {
    const failure: SetupFailure = { ...certificate, issue: "hostMismatch", overridable: false };
    const failed = { role: "outgoing", failure } as const;
    expect(verifyFailed(verifying, failed).step).toEqual({ kind: "password", failed });
  });

  it("goes back to the manual form with the tried config to edit the servers", () => {
    const failure: SetupFailure = { kind: "noTlsOnPort", port: 465 };
    const refused = stages(verifying, { kind: "failed", role: "outgoing", failure });
    const editing = editServerSettings({ ...refused, error: "stale" });
    expect(editing).toMatchObject({ step: { kind: "manual-config" }, config, error: null });
    expect(back(editing).step.kind).toBe("config-found");
    expect(continueToPassword(editing).step).toEqual({ kind: "password", failed: null });
    expect(editServerSettings(verifying)).toBe(verifying);
    expect(editServerSettings({ ...atPassword, config: null })).toMatchObject({
      step: { kind: "password" },
    });
  });

  it("ends in success with the saved account and no setup", () => {
    const verified = stages(verifying, { kind: "verified" });
    expect(verified.step.kind).toBe("verifying");
    const done = finished(verified, 12);
    expect(done).toMatchObject({ step: { kind: "success", accountId: 12 }, setupId: null });
    expect(abandonedSetup(verified, done)).toBeNull();
  });
});

describe("account setup: back", () => {
  it("follows previousStep and keeps what was typed", () => {
    expect(back(atPassword).step.kind).toBe("config-found");
    expect(back(continueToPassword(configEdited(notFound, config))).step.kind).toBe(
      "manual-config",
    );
    expect(back(editManually(found)).step.kind).toBe("config-found");
    const restarted = back(found);
    expect(restarted).toMatchObject({
      step: { kind: "email" },
      setupId: null,
      email: "bo@mrv.test",
    });
  });

  it("abandons the setup when going back to the email step", () => {
    expect(abandonedSetup(lookingUp, back(lookingUp))).toBe(7);
    expect(abandonedSetup(notFound, back(notFound))).toBe(7);
    expect(abandonedSetup(atPassword, back(atPassword))).toBeNull();
  });

  it("can't go back while verifying or after success", () => {
    expect(back(verifying)).toBe(verifying);
    const done = finished(verifying, 3);
    expect(back(done)).toBe(done);
  });
});
