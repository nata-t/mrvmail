// design-ref: error-state | U2 drawings (illustration-uses.ts: sync-error, offline) in the shared state layout; no error-state capture (missing-reference)
import { Button } from "../../primitives/button";
import { StateLayout, type StateLayoutProps } from "../state-layout";

export type ErrorStateProps = Omit<StateLayoutProps, "moment"> & {
  /** Defaults to the sync error drawing. */
  moment?: StateLayoutProps["moment"];
  /** Adds a "Try again" button when no other action is given. */
  onRetry?: () => void;
};

/** Something failed: announced to screen readers, with a way to retry. */
export function ErrorState({ moment = "sync-error", onRetry, action, ...props }: ErrorStateProps) {
  const retry = onRetry && (
    <Button variant="secondary" onClick={onRetry}>
      Try again
    </Button>
  );
  return (
    <StateLayout
      slot="error-state"
      role="alert"
      moment={moment}
      action={action ?? retry}
      {...props}
    />
  );
}
