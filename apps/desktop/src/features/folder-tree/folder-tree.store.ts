import { useCallback, useMemo } from "react";
import { z } from "zod";

import { useSetting } from "@/shared/core-client";

/**
 * `ui.folder_tree.collapsed`: the folders whose subfolders are folded. A
 * folder absent from the list is open, so newly discovered folders start
 * open and the list stays short.
 */
const collapsedSchema = z.object({ collapsed: z.array(z.number()) });
type CollapsedSetting = z.infer<typeof collapsedSchema>;

const nothingCollapsed: CollapsedSetting = { collapsed: [] };

// ANCHOR: folder_tree_store
/** Which folders are folded, kept across restarts and shared by every tab. */
export function useCollapsedFolders() {
  const [setting, setSetting, { isLoading }] = useSetting(
    "ui.folder_tree.collapsed",
    collapsedSchema,
    nothingCollapsed,
  );
  const collapsed = useMemo(() => new Set(setting.collapsed), [setting]);
  const setOpen = useCallback(
    (id: number, open: boolean) => {
      const next = setting.collapsed.filter((other) => other !== id);
      if (!open) next.push(id);
      setSetting({ collapsed: next });
    },
    [setting, setSetting],
  );
  return { collapsed, setOpen, isLoading };
}
// ANCHOR_END: folder_tree_store
