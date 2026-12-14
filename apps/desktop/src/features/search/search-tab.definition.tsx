// design-ref: search-results, empty-state | placeholder until Phase 15: the pane-size empty-state with Notion Club "research-panel" (no-search-results); U1 "search" icon
import { z } from "zod";

import { restoreWith, type TabTypeDefinition } from "@/features/tabs";
import { EmptyState } from "@/shared/design-system";

export type SearchTabState = Record<string, never>;

/** A search tab. Search arrives in Phase 15; until then it says so. */
export const searchTabType: TabTypeDefinition<SearchTabState> = {
  type: "search",
  canClose: () => true,
  title: () => "Search",
  icon: "search",
  render: () => (
    <EmptyState
      moment="no-search-results"
      title="Search comes in Phase 15"
      body="This tab will search all your mail."
    />
  ),
  persist: () => null,
  restore: restoreWith(z.object({}).strict()),
};
