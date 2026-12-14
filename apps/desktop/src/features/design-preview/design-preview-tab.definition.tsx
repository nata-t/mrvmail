// design-ref: app-frame | the design-preview tab type (dev only): renders design-preview.tsx in a tab; U1 "views" icon
import { z } from "zod";

import { restoreWith, type TabTypeDefinition } from "@/features/tabs";

import { DesignPreview } from "./design-preview";

export type DesignPreviewTabState = Record<string, never>;

/** The Design Preview as a tab, one at most. Registered only in dev builds. */
export const designPreviewTabType: TabTypeDefinition<DesignPreviewTabState> = {
  type: "design-preview",
  maxTabs: 1,
  canClose: () => true,
  title: () => "Design preview",
  icon: "views",
  render: () => <DesignPreview />,
  persist: (state) => state,
  restore: restoreWith(z.object({}).strict()),
};
