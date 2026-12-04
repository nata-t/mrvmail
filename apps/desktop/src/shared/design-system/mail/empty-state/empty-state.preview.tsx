// design-ref: empty-state | empty-state.tsx: pane and inline sizes, with and without an action
import { Button } from "../../primitives/button";
import { ThemePair } from "../theme-pair";
import { EmptyState } from "./empty-state";

export function EmptyStatePreview() {
  return (
    <ThemePair>
      <EmptyState title="You're all caught up" body="New mail will show up here." />
      <EmptyState
        moment="no-search-results"
        size="inline"
        title="No messages match"
        body="Try fewer words or another folder."
        action={<Button variant="secondary">Search all mail</Button>}
      />
    </ThemePair>
  );
}
