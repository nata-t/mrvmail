import type { ReactNode } from "react";

import type { SettingsPageId } from "./settings-pages";

const registered = new Map<SettingsPageId, () => ReactNode>();

// ANCHOR: register_settings_page
/**
 * Fills a settings page from another feature, such as the account pages
 * (Phase 6.7). The app registers them at start, so this feature never
 * imports the features whose pages it shows.
 */
export function registerSettingsPage(id: SettingsPageId, render: () => ReactNode): void {
  registered.set(id, render);
}
// ANCHOR_END: register_settings_page

/** Every registered page, rendered. */
export function registeredSettingsPages(): Partial<Record<SettingsPageId, ReactNode>> {
  return Object.fromEntries([...registered].map(([id, render]) => [id, render()]));
}
