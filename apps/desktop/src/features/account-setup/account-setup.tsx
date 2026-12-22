// design-ref: account-connect | U7 Sign Up / Homepage; placeholder first-run state (U3 "first-run") until the step screens land
import { EmptyState } from "@/shared/design-system";

import { useAccountSetupStore } from "./account-setup.store";

// TODO(phase-6.6.4): show the email step and the other step screens instead.
/** The Add Account tab: one screen per step of the setup. */
export function AccountSetupView() {
  const step = useAccountSetupStore((state) => state.step.kind);
  return (
    <EmptyState
      moment="first-run"
      title="Add an email account"
      body={`Account setup is being built (step: ${step}).`}
    />
  );
}
