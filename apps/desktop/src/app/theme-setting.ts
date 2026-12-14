import { z } from "zod";

import type { Transport } from "@/shared/core-client";
import type { ThemeSettings } from "@/shared/design-system";

/** `ui.theme`: what the Appearance page saves. */
export const themeSettingSchema = z.object({
  theme: z.enum(["light", "dark", "system"]),
  density: z.enum(["compact", "normal", "relaxed"]),
  fontScale: z.enum(["sm", "md", "lg", "xl"]),
});

// ANCHOR: load_theme
/**
 * Reads `ui.theme` before the first render, so the window opens in the saved
 * theme instead of flashing the default one. Anything unreadable gives the
 * defaults.
 */
export async function loadThemeSettings(transport: Transport): Promise<Partial<ThemeSettings>> {
  try {
    const parsed = themeSettingSchema.safeParse(await transport.settingsGet("app", "ui.theme"));
    return parsed.success ? parsed.data : {};
  } catch {
    return {};
  }
}
// ANCHOR_END: load_theme
