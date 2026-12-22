// design-ref: account-connect, loading-state | U7 screenshots/onboarding-welcome__sign-in__light__01 (the setup column); loading-state skeleton blocks in the shape of the coming card (still, no pulse); U10 contact-sales card
import { Skeleton } from "@/shared/design-system";

import { SetupColumn } from "../setup-column";

export interface LookingUpProps {
  email: string;
  /** The host and port being guessed, when guessing. */
  probe: { host: string; port: number } | null;
  onBack: () => void;
}

/** While the lookup runs: where it is looking, over the shape of the card to come. */
export function LookingUp({ email, probe, onBack }: LookingUpProps) {
  const domain = email.split("@")[1] ?? email;
  const status = probe
    ? `Nothing published. Trying ${probe.host}:${String(probe.port)}…`
    : `Asking your provider and the Thunderbird ISPDB about ${domain}…`;
  return (
    <SetupColumn title="Looking up settings" subtitle={domain} width="form" onBack={onBack}>
      <p role="status" className="text-sm text-text-muted">
        {status}
      </p>
      <div className="flex flex-col gap-3 rounded-md bg-surface-sunken px-4 py-4">
        {[0, 1].map((row) => (
          <div key={row} className="flex items-center gap-3">
            <Skeleton className="size-4 bg-surface-selected-nav" />
            <div className="flex flex-1 flex-col gap-1.5">
              <Skeleton className="h-3 w-1/4 bg-surface-selected-nav" />
              <Skeleton className="h-4 w-2/3 bg-surface-selected-nav" />
            </div>
          </div>
        ))}
      </div>
    </SetupColumn>
  );
}
