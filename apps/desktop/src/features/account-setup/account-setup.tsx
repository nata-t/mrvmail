// design-ref: account-connect, dialog | U7 Sign Up (one screen per step of the setup, in the setup column); cert-dialog.tsx over the password step
import { useAccountSetupStore, type AccountSetupStore } from "./account-setup.store";
import { CertDialog } from "./cert-dialog/cert-dialog";
import { ConfigFound } from "./config-found/config-found";
import { LookingUp } from "./config-found/looking-up";
import { EmailStep } from "./email-step/email-step";
import { ManualConfig } from "./manual-config/manual-config";
import { OAuthWaiting } from "./oauth-waiting/oauth-waiting";
import { closeAccountSetup } from "./open-account-setup";
import { PasswordStep } from "./password-step/password-step";
import { Success } from "./success/success";
import { useSetupFlow, type SetupFlow } from "./use-setup-flow";

interface StepProps {
  state: AccountSetupStore;
  flow: SetupFlow;
}

/** From the address to a config: email, looking up, found, manual. */
function LookupSteps({ state, flow }: StepProps) {
  const { step } = state;
  if (step.kind === "looking-up") {
    return <LookingUp email={state.email} probe={step.probe} onBack={flow.back} />;
  }
  if (step.kind === "config-found") {
    return (
      <ConfigFound
        config={state.config}
        onChange={state.configLoaded}
        onContinue={state.continueToPassword}
        onEditManually={state.editManually}
        onBack={flow.back}
        provider={state.oauthProvider}
        onSignIn={() => void flow.signInWithBrowser()}
        onUseAppPassword={state.appPasswordChosen}
        error={state.error}
      />
    );
  }
  if (step.kind === "oauth-waiting") {
    return (
      <OAuthWaiting
        step={step}
        onReopen={() => void flow.signInWithBrowser()}
        onCancel={flow.cancelBrowser}
      />
    );
  }
  if (step.kind === "manual-config") {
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
  }
  return (
    <EmailStep
      defaults={{ email: state.email, realName: state.realName }}
      error={state.error}
      onSubmit={flow.start}
    />
  );
}

/** Signing in: the password (waiting while verifying), the certificate prompt over it. */
function LoginSteps({ state, flow }: StepProps) {
  const { step } = state;
  return (
    <>
      <PasswordStep
        email={state.email}
        failed={step.kind === "password" ? step.failed : null}
        error={state.error}
        busy={step.kind !== "password"}
        onSubmit={flow.verify}
        onEditServers={state.editServerSettings}
        onBack={flow.back}
      />
      {step.kind === "certificate" && (
        <CertDialog
          failure={step.failed.failure}
          onTrust={() => void flow.trustCertificate()}
          onCancel={state.certificateDeclined}
        />
      )}
    </>
  );
}

// ANCHOR: account_setup_view
/** The Add Account tab: one screen per step of the setup. */
export function AccountSetupView() {
  const flow = useSetupFlow();
  const state = useAccountSetupStore();
  switch (state.step.kind) {
    case "password":
    case "verifying":
    case "certificate":
      return <LoginSteps state={state} flow={flow} />;
    case "success":
      return (
        <Success
          email={state.email}
          onOpenInbox={() => {
            closeAccountSetup();
          }}
          onAddAnother={state.reset}
        />
      );
    default:
      return <LookupSteps state={state} flow={flow} />;
  }
}
// ANCHOR_END: account_setup_view
