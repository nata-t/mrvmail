import type { CertIssue, ServerRole, SetupFailure } from "@/shared/core-client";

import type { FailedLogin } from "../account-setup.types";

/** What the password step says about a failed sign-in. */
export interface FailureCopy {
  title: string;
  body: string;
}

// Thunderbird's account hub strings (`accountHub.ftl`, `accountSetup.ftl`)
// say what went wrong; these also say which server and what to do, without
// blaming anyone.

const SERVER_NAMES: Record<ServerRole, string> = {
  incoming: "Incoming server (IMAP)",
  outgoing: "Outgoing server (SMTP)",
};

const CERTIFICATE_TITLES: Record<CertIssue, string> = {
  untrusted: "the certificate isn't trusted",
  expired: "the certificate has expired",
  hostMismatch: "the certificate is for a different server",
};

const FIX_SECURITY = "Change Connection security in the server settings and try again.";

function certificateBody(host: string, issue: CertIssue): string {
  switch (issue) {
    case "untrusted":
      return `${host} uses a certificate that no known authority vouches for. Trust it only if you expected one, for example on your own server.`;
    case "expired":
      return `The certificate of ${host} is no longer valid. Your provider needs to renew it; until then, trust it only if you expected this.`;
    case "hostMismatch":
      return `${host} presented a certificate issued for another name, so it can't be trusted. Check the host name in the server settings.`;
  }
}

type SecurityFailure = Extract<
  SetupFailure,
  { kind: "startTlsMissing" | "noTlsOnPort" | "noGreeting" }
>;

/** A "Connection security" that doesn't fit the server or its port. */
function securityCopy(failure: SecurityFailure): FailureCopy {
  switch (failure.kind) {
    case "startTlsMissing":
      return {
        title: "STARTTLS isn't offered",
        body: "The settings ask for STARTTLS, which this server doesn't support. Choose SSL/TLS or another port in the server settings.",
      };
    case "noTlsOnPort":
      return {
        title: "this port doesn't use SSL/TLS",
        body: `Port ${String(failure.port)} expects STARTTLS or no encryption. ${FIX_SECURITY}`,
      };
    case "noGreeting":
      return {
        title: "no answer on this port",
        body: `Port ${String(failure.port)} didn't greet, which usually means it expects SSL/TLS. ${FIX_SECURITY}`,
      };
  }
}

/** What went wrong and what to do, before the server's name is added. */
function baseCopy(failure: SetupFailure): FailureCopy {
  switch (failure.kind) {
    case "authFailed":
      return {
        title: "the username or password wasn't accepted",
        body: "Check the password. Some providers ask for an app password instead of your usual one.",
      };
    case "certificate":
      return {
        title: CERTIFICATE_TITLES[failure.issue],
        body: certificateBody(failure.host, failure.issue),
      };
    case "network":
      return {
        title: "couldn't connect",
        body: "Check your connection, then the host name and port in the server settings.",
      };
    case "timeout":
      return {
        title: "no answer in time",
        body: "It may be busy, or a firewall may be in the way. Try again in a moment.",
      };
    case "oAuthRejected":
      return {
        title: "the sign-in was refused",
        body: `The server said: "${failure.server_text}". Your provider may have turned this kind of access off; ask your administrator, or use an app password instead.`,
      };
    default:
      return securityCopy(failure);
  }
}

// ANCHOR: failure_copy
/**
 * The title and advice for each way a sign-in can fail (`VerifyError` in
 * the core), led by the server it failed on: "Outgoing server (SMTP): this
 * port doesn't use SSL/TLS".
 */
export function failureCopy({ role, failure }: FailedLogin): FailureCopy {
  const { title, body } = baseCopy(failure);
  return { title: `${SERVER_NAMES[role]}: ${title}`, body };
}
// ANCHOR_END: failure_copy
