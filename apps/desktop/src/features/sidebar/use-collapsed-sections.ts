import { useCallback } from "react";
import { z } from "zod";

import { useSetting } from "@/shared/core-client";

/** `ui.sidebar`: which sections are folded, by section id (`account:<id>`). */
const sidebarSchema = z.object({ collapsed: z.array(z.string()) });
type SidebarSetting = z.infer<typeof sidebarSchema>;

const nothingCollapsed: SidebarSetting = { collapsed: [] };

/** Which sidebar sections are collapsed, kept across restarts. */
export function useCollapsedSections() {
  const [setting, setSetting, { isLoading }] = useSetting(
    "ui.sidebar",
    sidebarSchema,
    nothingCollapsed,
  );
  const isCollapsed = useCallback((id: string) => setting.collapsed.includes(id), [setting]);
  const toggle = useCallback(
    (id: string) => {
      const collapsed = setting.collapsed.includes(id)
        ? setting.collapsed.filter((other) => other !== id)
        : [...setting.collapsed, id];
      setSetting({ ...setting, collapsed });
    },
    [setting, setSetting],
  );
  return { isCollapsed, toggle, isLoading };
}
