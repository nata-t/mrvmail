// design-ref: oauth-waiting, account-connect, error-state | U7 screenshots/onboarding-welcome__sign-in__light__01 (the centred sign-in column: drawing, 24px bold heading over a faint subtitle, full-width buttons stacked 10px apart); U2 browser-sign-in (office-club on-the-laptop); inline Alert (danger) as on the password step; U1 browser, warning
import { useEffect, useState } from "react";

import type { OAuthProvider } from "@/shared/core-client";
import {
  Alert,
  AlertDescription,
  AlertTitle,
  Button,
  Icon,
  Illustration,
} from "@/shared/design-system";

import type { OAuthWaitingStep } from "../account-setup.types";
import { SetupColumn } from "../setup-column";
import { oauthIssueCopy, providerName } from "./oauth-waiting.logic";

export interface OAuthWaitingProps {
  step: OAuthWaitingStep;
  onReopen: () => void;
  onCancel: () => void;
}

/** `true` once `at` (ms since the epoch) has passed; "Open the browser again" waits for it. */
function usePassed(at: number): boolean {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const wait = at - Date.now();
    if (wait <= 0) return undefined;
    const timer = setTimeout(() => {
      setNow(Math.max(Date.now(), at));
    }, wait);
    return () => {
      clearTimeout(timer);
    };
  }, [at]);
  return now >= at;
}

function IssueAlert({ step }: { step: OAuthWaitingStep }) {
  if (!step.issue) return null;
  const copy = oauthIssueCopy(step.issue, step.provider);
  return (
    <Alert variant="danger">
      <Icon name="warning" size="sm" />
      <AlertTitle>{copy.title}</AlertTitle>
      <AlertDescription>{copy.body}</AlertDescription>
    </Alert>
  );
}

function title(step: OAuthWaitingStep): string {
  return step.issue ? "The sign-in didn't finish" : "Continue in your browser";
}

function subtitle(step: OAuthWaitingStep, provider: OAuthProvider): string {
  if (step.verifying) return "Checking the sign-in…";
  if (step.issue) return "Try again, or cancel to choose another way";
  return `Sign in to ${providerName(provider)} in the window that opened`;
}

// ANCHOR: oauth_waiting
/** "Continue in your browser": the provider's page is open in the system browser. */
export function OAuthWaiting({ step, onReopen, onCancel }: OAuthWaitingProps) {
  const canReopen = usePassed(step.reopenAt) && !step.verifying;
  return (
    <SetupColumn
      art={<Illustration name="browser-sign-in" size="md" />}
      title={title(step)}
      subtitle={subtitle(step, step.provider)}
    >
      <IssueAlert step={step} />
      <div className="flex flex-col gap-2.5">
        <Button variant="secondary" className="w-full" disabled={!canReopen} onClick={onReopen}>
          <Icon name="browser" size="sm" />
          Open the browser again
        </Button>
        <Button variant="ghost" className="w-full" disabled={step.verifying} onClick={onCancel}>
          Cancel
        </Button>
      </div>
    </SetupColumn>
  );
}
// ANCHOR_END: oauth_waiting
