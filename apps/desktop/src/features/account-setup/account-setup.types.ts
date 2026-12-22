import type { AccountConfig, AccountId, SetupFailure, SetupId } from "@/shared/core-client";

/** A refused certificate the user may trust (Untrusted or Expired). */
export type CertificateFailure = Extract<SetupFailure, { kind: "certificate" }>;

/** Where the Add Account flow is; each kind is one screen. */
export type SetupStep =
  | { kind: "email" }
  /** `probe` is the host and port being guessed, when guessing. */
  | { kind: "looking-up"; probe: { host: string; port: number } | null }
  | { kind: "config-found" }
  | { kind: "manual-config" }
  /** `failure` is why the last login failed, shown above the field. */
  | { kind: "password"; failure: SetupFailure | null }
  | { kind: "verifying" }
  | { kind: "certificate"; failure: CertificateFailure }
  | { kind: "success"; accountId: AccountId };

export type SetupStepKind = SetupStep["kind"];

export interface AccountSetupState {
  step: SetupStep;
  /** The core's setup, from the lookup until the account is saved. */
  setupId: SetupId | null;
  email: string;
  realName: string;
  /** What the lookup found, then what the user edited. */
  config: AccountConfig | null;
  /** The lookup found a config, so Back from the manual form returns to it. */
  found: boolean;
  /**
   * A core call failed without a `failed` stage (a bad address, "this
   * account already exists"); shown on the current step until the next try.
   */
  error: string | null;
}
