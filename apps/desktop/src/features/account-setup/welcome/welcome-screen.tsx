// design-ref: onboarding-welcome | U7 screenshots/onboarding-welcome__sign-in__light__01 (column, heading and faint subtitle, full-width buttons: accent "Continue", bordered secondary below), U2 first-run (office-club growing) in place of the paper plane
import { Button, Illustration } from "@/shared/design-system";

import { SetupColumn } from "../setup-column";

export interface WelcomeScreenProps {
  onAddAccount: () => void;
  onUseLocalFolders: () => void;
}

// ANCHOR: welcome_screen
/** The first run with no mail account: add one, or keep mail in Local Folders. */
export function WelcomeScreen({ onAddAccount, onUseLocalFolders }: WelcomeScreenProps) {
  return (
    <SetupColumn
      art={<Illustration name="first-run" size="sm" />}
      title="Welcome to mrvmail"
      subtitle="Add an email account to get started"
    >
      {/* TODO(phase-7.5.1): "Continue with Google" and "Continue with Microsoft" go here. */}
      <div className="flex flex-col gap-2.5">
        <Button className="w-full" onClick={onAddAccount}>
          Add email account
        </Button>
        <Button variant="secondary" className="w-full" onClick={onUseLocalFolders}>
          Use local folders only
        </Button>
      </div>
      <p className="text-center text-xs text-text-faint">
        Local Folders keep mail on this computer only. You can add an account later from the
        sidebar.
      </p>
    </SetupColumn>
  );
}
// ANCHOR_END: welcome_screen
