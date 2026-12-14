import type { IconName } from "@/shared/design-system";

export type SettingsPageId =
  | "general"
  | "appearance"
  | "reading"
  | "composing"
  | "notifications"
  | "privacy"
  | "accounts"
  | "shortcuts"
  | "about";

export interface SettingsPage {
  id: SettingsPageId;
  title: string;
  icon: IconName;
  /** The phase that fills the page while it is empty. */
  phase: number;
}

// ANCHOR: settings_pages
/** The settings pages, in the order the page list shows them. */
export const SETTINGS_PAGES: readonly SettingsPage[] = [
  { id: "general", title: "General", icon: "settings", phase: 28 },
  { id: "appearance", title: "Appearance", icon: "eye", phase: 3 },
  { id: "reading", title: "Reading", icon: "mail", phase: 28 },
  { id: "composing", title: "Composing", icon: "compose", phase: 28 },
  { id: "notifications", title: "Notifications", icon: "bell", phase: 28 },
  { id: "privacy", title: "Privacy", icon: "lock", phase: 28 },
  { id: "accounts", title: "Accounts", icon: "user", phase: 6 },
  { id: "shortcuts", title: "Shortcuts", icon: "list", phase: 3 },
  { id: "about", title: "About", icon: "info", phase: 3 },
];
// ANCHOR_END: settings_pages

export const SETTINGS_PAGE_IDS = SETTINGS_PAGES.map((page) => page.id) as [
  SettingsPageId,
  ...SettingsPageId[],
];

export function settingsPage(id: SettingsPageId): SettingsPage {
  return SETTINGS_PAGES.find((page) => page.id === id) ?? (SETTINGS_PAGES[0] as SettingsPage);
}
