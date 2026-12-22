import { describe, expect, it } from "vitest";

import { createTabRegistry, restoreTabs } from "@/features/tabs";

import { firstTab, registerAppTabTypes } from "./tab-types";

describe("app tab types", () => {
  it("registers mail, message, compose, search, settings and account setup, mail the default", () => {
    const registry = createTabRegistry();
    registerAppTabTypes(registry, false);
    expect(registry.all().map((def) => def.type)).toEqual([
      "mail",
      "message",
      "compose",
      "search",
      "settings",
      "account-setup",
    ]);
    expect(registry.defaultType()?.type).toBe("mail");
  });

  it("adds the design preview, at most one, only in dev builds", () => {
    const registry = createTabRegistry();
    registerAppTabTypes(registry, true);
    expect(registry.get("design-preview")?.maxTabs).toBe(1);
  });

  it("starts a window with one first mail tab that can't close", () => {
    const registry = createTabRegistry();
    registerAppTabTypes(registry, false);
    const { tabs } = restoreTabs(null, registry, firstTab);
    const [first] = tabs;
    expect(tabs).toHaveLength(1);
    expect(first && registry.get(first.type)?.canClose(first.state)).toBe(false);
    expect(first && registry.get(first.type)?.title(first.state)).toBe("Mail");
  });

  it("saves a mail tab without its selected message and restores it", () => {
    const registry = createTabRegistry();
    registerAppTabTypes(registry, false);
    const mail = registry.get("mail");
    const state = {
      folderId: 106,
      folderName: "Archives",
      messageId: 42,
      sidebarVisible: true,
      readerVisible: false,
      first: true,
    };
    const saved = mail?.persist(state);
    expect(saved).toMatchObject({ folderId: 106, messageId: null });
    expect(mail?.restore(saved)).toEqual({ ...state, messageId: null });
    expect(mail?.restore({ folderId: "106" })).toBeNull();
  });

  it("doesn't save placeholder tabs", () => {
    const registry = createTabRegistry();
    registerAppTabTypes(registry, false);
    expect(registry.get("compose")?.persist({})).toBeNull();
    expect(registry.get("search")?.persist({})).toBeNull();
    expect(registry.get("account-setup")?.persist({})).toBeNull();
    expect(registry.get("account-setup")?.maxTabs).toBe(1);
  });
});
