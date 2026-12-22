// design-ref: account-connect | U7 Sign Up (one screen per step of the setup, in the setup column); U2 first-run for steps still being built
import { EmptyState } from "@/shared/design-system";

import { useAccountSetupStore } from "./account-setup.store";
import { ConfigFound } from "./config-found/config-found";
import { LookingUp } from "./config-found/looking-up";
import { EmailStep } from "./email-step/email-step";
import { useSetupFlow } from "./use-setup-flow";

// ANCHOR: account_setup_view
/** The Add Account tab: one screen per step of the setup. */
export function AccountSetupView() {
  const flow = useSetupFlow();
  const state = useAccountSetupStore();
  const { step } = state;
  switch (step.kind) {
    case "email":
      return (
        <EmailStep
          defaults={{ email: state.email, realName: state.realName }}
          error={state.error}
          onSubmit={flow.start}
        />
      );
    case "looking-up":
      return <LookingUp email={state.email} probe={step.probe} onBack={flow.back} />;
    case "config-found":
      return (
        <ConfigFound
          config={state.config}
          onChange={state.configLoaded}
          onContinue={state.continueToPassword}
          onEditManually={state.editManually}
          onBack={flow.back}
        />
      );
    default:
      // TODO(phase-6.6.6): the manual form, password and success screens.
      return <EmptyState moment="first-run" title="Looking up your settings" />;
  }
}
// ANCHOR_END: account_setup_view
