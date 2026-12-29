// design-ref: error-state, message-card | ErrorState (shared state layout) with the U2 "offline" drawing (illustration-uses.ts: notion-club no-answer), inline size inside the body column of U5; no error-state capture (missing-reference)
import { Button, ErrorState } from "@/shared/design-system";

export interface BodyUnavailableProps {
  /** Asks the core for the body again. */
  onRetry: () => void;
  /** The fetch failed while connected: a server problem, not the network. */
  failed?: boolean | undefined;
}

// ANCHOR: body_unavailable
/**
 * The body isn't here and couldn't be fetched: offline, or the server
 * refused. A Retry asks again; the message's headers above stay readable.
 */
export function BodyUnavailable({ onRetry, failed = false }: BodyUnavailableProps) {
  return (
    <ErrorState
      moment="offline"
      size="inline"
      title={failed ? "This message couldn't be downloaded" : "This message isn't downloaded yet"}
      body={failed ? "The server didn't send it. Try again in a moment." : "Connect to read it."}
      action={
        <Button variant="secondary" onClick={onRetry}>
          Retry
        </Button>
      }
    />
  );
}
// ANCHOR_END: body_unavailable
