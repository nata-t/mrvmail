import type {
  AccountConfig,
  AccountId,
  ServerRole,
  SetupFailure,
  SetupId,
} from "@/shared/core-client";

/** A refused certificate the user may trust (Untrusted or Expired). */
export type CertificateFailure = Extract<SetupFailure, { kind: "certificate" }>;

/** Why a login failed and on which server: the `failed` stage without its kind. */
export interface FailedLogin<F extends SetupFailure = SetupFailure> {
  role: ServerRole;
  failure: F;
}

/** Where the Add Account flow is; each kind is one screen. */
export type SetupStep =
  | { kind: "email" }
  /** `probe` is the host and port being guessed, when guessing. */
  | { kind: "looking-up"; probe: { host: string; port: number } | null }
  | { kind: "config-found" }
  | { kind: "manual-config" }
  /** `failed` is why and where the last login failed, shown below the field. */
  | { kind: "password"; failed: FailedLogin | null }
  | { kind: "verifying" }
  | { kind: "certificate"; failed: FailedLogin<CertificateFailure> }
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
