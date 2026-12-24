import type { OAuthFailure, OAuthProvider } from "@/shared/core-client";

import type { OAuthIssue } from "../account-setup.types";
import { failureCopy, type FailureCopy } from "../password-step/verify-error.logic";

const PROVIDER_NAMES: Record<OAuthProvider, string> = {
  google: "Google",
  microsoft: "Microsoft",
};

/** "Google" or "Microsoft", for the button and the waiting screen. */
export function providerName(provider: OAuthProvider): string {
  return PROVIDER_NAMES[provider];
}

function browserCopy(failure: OAuthFailure, provider: string): FailureCopy {
  switch (failure.kind) {
    case "denied":
      return {
        title: "Access wasn't allowed",
        body: `${provider} said no to mrvmail. To add the account, sign in again and choose Allow.`,
      };
    case "timedOut":
      return {
        title: "The sign-in took too long",
        body: "Nothing came back from the browser in five minutes. Open it again to try once more.",
      };
    case "noBrowser":
      return {
        title: "No browser opened",
        body: "mrvmail couldn't start your web browser. Check that one is installed and set as the default.",
      };
    case "tooSoon":
      return {
        title: "The browser was just opened",
        body: "Wait a moment, then open it again.",
      };
    case "network":
      return {
        title: `Couldn't reach ${provider}`,
        body: "Check your connection, then try again.",
      };
    case "refused":
      return { title: `${provider} refused the sign-in`, body: failure.message };
  }
}

// ANCHOR: oauth_issue_copy
/** The inline error for a browser sign-in that didn't end in a saved account. */
export function oauthIssueCopy(issue: OAuthIssue, provider: OAuthProvider): FailureCopy {
  if (issue.kind === "login") return failureCopy(issue.failed);
  return browserCopy(issue.failure, providerName(provider));
}
// ANCHOR_END: oauth_issue_copy
