import { createTransport, type Transport } from "@/shared/core-client";
import type { ThemeSettings } from "@/shared/design-system";

import { loadThemeSettings } from "./theme-setting";

export interface Boot {
  transport: Transport;
  theme: Partial<ThemeSettings>;
}

/** What the window needs before its first render: the transport and the saved theme. */
export async function boot(): Promise<Boot> {
  const transport = createTransport();
  return { transport, theme: await loadThemeSettings(transport) };
}
