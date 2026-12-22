// design-ref: account-connect | U7 Sign Up (one screen per step of the setup, in the setup column); U2 first-run for steps still being built
import { EmptyState } from "@/shared/design-system";

import { useAccountSetupStore } from "./account-setup.store";
import { CertDialog } from "./cert-dialog/cert-dialog";
import { ConfigFound } from "./config-found/config-found";
import { LookingUp } from "./config-found/looking-up";
import { EmailStep } from "./email-step/email-step";
import { ManualConfig } from "./manual-config/manual-config";
import { PasswordStep } from "./password-step/password-step";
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
    case "manual-config":
      return (
        <ManualConfig
          config={state.config}
          identity={state}
          found={state.found}
          error={state.error}
          onRetest={flow.retest}
          onContinue={(config) => {
            state.configEdited(config);
            state.continueToPassword();
          }}
          onBack={flow.back}
        />
      );
    case "password":
    case "verifying":
    case "certificate":
      return (
        <>
          <PasswordStep
            email={state.email}
            failure={step.kind === "password" ? step.failure : null}
            error={state.error}
            busy={step.kind !== "password"}
            onSubmit={flow.verify}
            onBack={flow.back}
          />
          {step.kind === "certificate" && (
            <CertDialog
              failure={step.failure}
              onTrust={() => void flow.trustCertificate()}
              onCancel={state.certificateDeclined}
            />
          )}
        </>
      );
    default:
      // TODO(phase-6.6.8): the success screen.
      return <EmptyState moment="first-run" title="Looking up your settings" />;
  }
}
// ANCHOR_END: account_setup_view
