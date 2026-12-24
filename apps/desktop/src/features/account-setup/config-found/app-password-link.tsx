// design-ref: account-connect, settings-row | U7 screenshots/onboarding-welcome__sign-in__light__01 (the accent link and the faint helper line under the form); U10 figma-export/contact-sales-page (helper text below a field)
import type { OAuthProvider } from "@/shared/core-client";
import { Button } from "@/shared/design-system";

export interface AppPasswordLinkProps {
  provider: OAuthProvider | null;
  onUseAppPassword: () => void;
}

const HELP: Record<OAuthProvider, string> = {
  google: "Google accounts need 2-Step Verification turned on to make an app password.",
  microsoft: "Personal Microsoft accounts with two-step verification can make one.",
};

// ANCHOR: app_password_link
/** "Use an app password instead": signs in with a password the provider made for mrvmail. */
export function AppPasswordLink({ provider, onUseAppPassword }: AppPasswordLinkProps) {
  const help = provider ? HELP[provider] : "Your provider has to allow app passwords.";
  return (
    <div className="flex flex-col items-start gap-1">
      <Button variant="link" size="sm" className="px-0" onClick={onUseAppPassword}>
        Use an app password instead
      </Button>
      <p className="text-xs text-text-faint">{help}</p>
    </div>
  );
}
// ANCHOR_END: app_password_link
