// design-ref: account-connect | U7 screenshots/onboarding-welcome__sign-in__light__01 (the full-width outlined "Continue with Google / Microsoft" buttons: icon at the left, label centred); U1 browser (the library has no provider marks, so the browser icon stands in)
import type { OAuthProvider } from "@/shared/core-client";
import { Button, Icon } from "@/shared/design-system";

import { providerName } from "../oauth-waiting/oauth-waiting.logic";

export interface ProviderButtonProps {
  provider: OAuthProvider;
  onClick: () => void;
}

/** "Sign in with Google": opens the provider's page in the browser. */
export function ProviderButton({ provider, onClick }: ProviderButtonProps) {
  return (
    <Button variant="secondary" className="relative w-full" onClick={onClick}>
      <Icon name="browser" size="sm" className="absolute start-3" />
      Sign in with {providerName(provider)}
    </Button>
  );
}
