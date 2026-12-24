// design-ref: account-connect | U7 screenshots/onboarding-welcome__sign-in__light__01 (the full-width outlined "Continue with Google / Microsoft" buttons: icon at the left, label centred); U1 provider-google, provider-microsoft (the provider marks redrawn in the library's line style)
import type { OAuthProvider } from "@/shared/core-client";
import { Button, Icon, type IconName } from "@/shared/design-system";

import { providerName } from "../oauth-waiting/oauth-waiting.logic";

const marks: Record<OAuthProvider, IconName> = {
  google: "provider-google",
  microsoft: "provider-microsoft",
};

export interface ProviderButtonProps {
  provider: OAuthProvider;
  onClick: () => void;
}

/** "Sign in with Google": opens the provider's page in the browser. */
export function ProviderButton({ provider, onClick }: ProviderButtonProps) {
  return (
    <Button variant="secondary" className="relative w-full" onClick={onClick}>
      <Icon name={marks[provider]} size="sm" className="absolute start-3" />
      Sign in with {providerName(provider)}
    </Button>
  );
}
