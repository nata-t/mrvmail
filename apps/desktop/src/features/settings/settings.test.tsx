import { fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { beforeEach, describe, expect, it } from "vitest";

import { emptyTabs, tabRegistry, useTabsStore } from "@/features/tabs";

import { openSettings } from "./open-settings";
import { registerSettingsPage } from "./settings-page-registry";
import type { SettingsPageId } from "./settings-pages";
import { settingsTabType } from "./settings-tab.definition";
import { SettingsView } from "./settings";

function Settings({ start = "general" }: { start?: SettingsPageId }) {
  const [pageId, setPageId] = useState<SettingsPageId>(start);
  return <SettingsView pageId={pageId} onPageChange={setPageId} />;
}

describe("SettingsView", () => {
  it("lists the pages and shows the chosen one", () => {
    render(<Settings />);
    const nav = screen.getByRole("navigation", { name: "Settings pages" });
    expect(nav.querySelectorAll("button")).toHaveLength(9);
    expect(screen.getByRole("button", { name: "General" })).toHaveAttribute("aria-current", "page");
    fireEvent.click(screen.getByRole("button", { name: "Reading" }));
    expect(screen.getByRole("heading", { level: 1, name: "Reading" })).toBeInTheDocument();
    expect(screen.getByText("Reading settings come in Phase 28")).toBeInTheDocument();
  });

  it("names Phase 6 for Accounts", () => {
    render(<Settings start="accounts" />);
    expect(screen.getByText("Accounts settings come in Phase 6")).toBeInTheDocument();
  });
});

describe("openSettings", () => {
  beforeEach(() => {
    tabRegistry.register(settingsTabType);
    useTabsStore.getState().replace(emptyTabs);
  });

  it("opens one settings tab and focuses it on the page asked for", () => {
    openSettings();
    expect(useTabsStore.getState().tabs.map((tab) => tab.state)).toEqual([{ pageId: "general" }]);
    openSettings("about");
    const { tabs } = useTabsStore.getState();
    expect(tabs).toHaveLength(1);
    expect(tabs[0]?.state).toEqual({ pageId: "about" });
  });

  it("restores only known pages", () => {
    expect(settingsTabType.restore({ pageId: "about" })).toEqual({ pageId: "about" });
    expect(settingsTabType.restore({ pageId: "secret" })).toBeNull();
  });
});

describe("registerSettingsPage", () => {
  it("fills a page from another feature", () => {
    registerSettingsPage("composing", () => <p>Composer options</p>);
    const view = settingsTabType.render({
      tabId: "settings",
      state: { pageId: "composing" },
      active: true,
      updateState: () => undefined,
    });
    render(<>{view}</>);
    expect(screen.getByText("Composer options")).toBeInTheDocument();
  });
});
