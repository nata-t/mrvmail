// design-ref: composer-full, empty-state | placeholder until Phase 13: the pane-size empty-state with Notion Club "design-proposal" (send-success); U1 "compose" icon
import { z } from "zod";

import { restoreWith, type TabTypeDefinition } from "@/features/tabs";
import { EmptyState } from "@/shared/design-system";

export type ComposeTabState = Record<string, never>;

/** A compose tab. Writing mail arrives in Phase 13; until then it says so. */
export const composeTabType: TabTypeDefinition<ComposeTabState> = {
  type: "compose",
  canClose: () => true,
  title: () => "New message",
  icon: "compose",
  render: () => (
    <EmptyState
      moment="send-success"
      title="Writing mail comes in Phase 13"
      body="This tab will hold the composer."
    />
  ),
  persist: () => null,
  restore: restoreWith(z.object({}).strict()),
};
