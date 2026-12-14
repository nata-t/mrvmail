// design-ref: app-frame | no UI: theme-provider.tsx saving its settings to ui.theme
import type { ReactNode } from "react";

import { useSetting } from "@/shared/core-client";
import { ThemeProvider, type ThemeSettings } from "@/shared/design-system";

import { themeSettingSchema } from "./theme-setting";

const fallback = { theme: "system", density: "normal", fontScale: "md" } as const;

/** The theme provider, saving every change to `ui.theme`. */
export function PersistedThemeProvider({
  initial,
  children,
}: {
  initial: Partial<ThemeSettings>;
  children: ReactNode;
}) {
  const [, save] = useSetting("ui.theme", themeSettingSchema, fallback);
  return (
    <ThemeProvider initial={initial} onChange={save}>
      {children}
    </ThemeProvider>
  );
}
