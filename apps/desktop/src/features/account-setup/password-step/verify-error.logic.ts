import type { CertIssue, SetupFailure } from "@/shared/core-client";

/** What the password step says about a failed sign-in. */
export interface FailureCopy {
  title: string;
  body: string;
}

// Thunderbird's account hub strings (`accountHub.ftl`, `accountSetup.ftl`)
// say what went wrong; these also say what to do, without blaming anyone.

const CERTIFICATE_TITLES: Record<CertIssue, string> = {
  untrusted: "The server's certificate isn't trusted",
  expired: "The server's certificate has expired",
  hostMismatch: "The certificate is for a different server",
};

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

// ANCHOR: failure_copy
/** The title and advice for each way a sign-in can fail (`VerifyError` in the core). */
export function failureCopy(failure: SetupFailure): FailureCopy {
  switch (failure.kind) {
    case "authFailed":
      return {
        title: "The username or password wasn't accepted",
        body: "Check the password. Some providers ask for an app password instead of your usual one.",
      };
    case "startTlsMissing":
      return {
        title: "The server doesn't offer STARTTLS",
        body: "The settings ask for STARTTLS, which this server doesn't support. Choose SSL/TLS or another port in the server settings.",
      };
    case "noTlsOnPort":
      return {
        title: "This port doesn't use SSL/TLS",
        body: `Port ${String(failure.port)} expects STARTTLS or no encryption. Change Connection security in the server settings and try again.`,
      };
    case "noGreeting":
      return {
        title: "The server didn't answer on this port",
        body: `Nothing came back on port ${String(failure.port)}, which usually means it expects SSL/TLS. Change Connection security in the server settings and try again.`,
      };
    case "certificate":
      return {
        title: CERTIFICATE_TITLES[failure.issue],
        body: certificateBody(failure.host, failure.issue),
      };
    case "network":
      return {
        title: "Couldn't reach the server",
        body: "Check your connection, then the host name and port in the server settings.",
      };
    case "timeout":
      return {
        title: "The server took too long to answer",
        body: "It may be busy, or a firewall may be in the way. Try again in a moment.",
      };
  }
}
// ANCHOR_END: failure_copy
