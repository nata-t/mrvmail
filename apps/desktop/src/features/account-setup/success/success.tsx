// design-ref: account-connect | U7 screenshots/onboarding-welcome__sign-in__light__01 (the setup column: drawing, heading, faint subtitle, full-width accent button); U2 send-success (notion-club design-proposal)
import { Button, Illustration } from "@/shared/design-system";

import { SetupColumn } from "../setup-column";

export interface SuccessProps {
  email: string;
  onOpenInbox: () => void;
  onAddAnother: () => void;
}

// ANCHOR: success
/** The account is saved and in the sidebar. */
export function Success({ email, onOpenInbox, onAddAnother }: SuccessProps) {
  return (
    <SetupColumn
      art={<Illustration name="send-success" size="md" />}
      title={`${email} is ready`}
      subtitle="It's in the sidebar now"
    >
      <div className="flex flex-col gap-2.5">
        <Button className="w-full" onClick={onOpenInbox}>
          Open inbox
        </Button>
        <Button variant="secondary" className="w-full" onClick={onAddAnother}>
          Add another account
        </Button>
      </div>
    </SetupColumn>
  );
}
// ANCHOR_END: success
