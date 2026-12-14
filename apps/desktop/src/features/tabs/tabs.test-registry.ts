import { z } from "zod";

import { createTabRegistry, restoreWith, type TabRegistry } from "./tab-registry";

const mailState = z.object({ folderId: z.number(), first: z.boolean() });
const messageState = z.object({ messageId: z.number() });
const settingsState = z.object({ pageId: z.string() });

/** The tab types the logic tests use: a mail, message, settings and unsaved type. */
export function testRegistry(): TabRegistry {
  const registry = createTabRegistry();
  const common = { icon: "mail", render: () => null } as const;
  registry.register({
    ...common,
    type: "mail",
    isDefault: true,
    canClose: (state: z.infer<typeof mailState>) => !state.first,
    title: () => "Mail",
    persist: (state) => state,
    restore: restoreWith(mailState),
  });
  registry.register({
    ...common,
    type: "message",
    canClose: () => true,
    title: (state: z.infer<typeof messageState>) => `m${String(state.messageId)}`,
    persist: (state) => state,
    restore: restoreWith(messageState),
  });
  registry.register({
    ...common,
    type: "settings",
    maxTabs: 1,
    canClose: () => true,
    title: () => "Settings",
    persist: (state: z.infer<typeof settingsState>) => state,
    restore: restoreWith(settingsState),
  });
  registry.register({
    ...common,
    type: "scratch",
    canClose: () => true,
    title: () => "Scratch",
    persist: () => null,
    restore: () => null,
  });
  return registry;
}
