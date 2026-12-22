// design-ref: account-connect | U7 Sign Up (one screen per step of the setup, in the setup column); U2 first-run for steps still being built
import { EmptyState } from "@/shared/design-system";

import { useAccountSetupStore } from "./account-setup.store";
import { EmailStep } from "./email-step/email-step";
import { useSetupFlow } from "./use-setup-flow";

// ANCHOR: account_setup_view
/** The Add Account tab: one screen per step of the setup. */
export function AccountSetupView() {
  const flow = useSetupFlow();
  const state = useAccountSetupStore();
  switch (state.step.kind) {
    case "email":
      return (
        <EmailStep
          defaults={{ email: state.email, realName: state.realName }}
          error={state.error}
          onSubmit={flow.start}
        />
      );
    default:
      // TODO(phase-6.6.5): the looking-up and later step screens.
      return <EmptyState moment="first-run" title="Looking up your settings" />;
  }
}
// ANCHOR_END: account_setup_view
