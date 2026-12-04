// design-ref: error-state | error-state.tsx: sync error with retry, offline inline
import { ThemePair } from "../theme-pair";
import { ErrorState } from "./error-state";

export function ErrorStatePreview() {
  return (
    <ThemePair>
      <ErrorState
        title="Couldn't sync this folder"
        body="The server didn't answer. Your mail is safe on this computer."
        onRetry={() => undefined}
      />
      <ErrorState
        moment="offline"
        size="inline"
        title="You're offline"
        body="Messages will send when you reconnect."
      />
    </ThemePair>
  );
}
