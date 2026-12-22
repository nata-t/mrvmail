import { accountSetupTabType } from "@/features/account-setup";
import { composeTabType } from "@/features/composer";
import { designPreviewTabType } from "@/features/design-preview";
import { messageTabType } from "@/features/reader";
import { searchTabType } from "@/features/search";
import { settingsTabType } from "@/features/settings";
import { tabRegistry, type FirstTab, type TabRegistry } from "@/features/tabs";
import { firstMailTab, mailTabType } from "@/features/three-pane";

// ANCHOR: register_tab_types
/**
 * Every tab type the app knows; the design preview only in dev builds.
 */
export function registerAppTabTypes(
  registry: TabRegistry = tabRegistry,
  dev = import.meta.env.DEV,
): void {
  registry.register(mailTabType);
  registry.register(messageTabType);
  registry.register(composeTabType);
  registry.register(searchTabType);
  registry.register(settingsTabType);
  registry.register(accountSetupTabType);
  if (dev) registry.register(designPreviewTabType);
}
// ANCHOR_END: register_tab_types

/** Every window starts with this mail tab, which can't close. */
export const firstTab: FirstTab = { type: mailTabType.type, state: firstMailTab };
