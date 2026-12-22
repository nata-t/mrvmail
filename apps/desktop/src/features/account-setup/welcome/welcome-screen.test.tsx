import { act, fireEvent, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";

import { emptyTabs, tabRegistry, useTabsStore } from "@/features/tabs";
import { createMockTransport, type MockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { accountSetupTabType } from "../account-setup-tab.definition";
import { useWelcome } from "./use-welcome";
import { WelcomeScreen } from "./welcome-screen";

tabRegistry.register(accountSetupTabType);

beforeEach(() => {
  useTabsStore.getState().replace(emptyTabs);
});

/** The app's choice between the welcome and the tabs. */
function Gate() {
  const welcome = useWelcome();
  if (welcome.pending) return <p>Loading</p>;
  if (!welcome.show) return <p>Tabs</p>;
  return (
    <WelcomeScreen onAddAccount={welcome.addAccount} onUseLocalFolders={welcome.useLocalFolders} />
  );
}

const localFolders = { id: 1, kind: "local", display_name: "Local Folders", email: null } as const;

function noAccounts(): MockTransport {
  return createMockTransport({ accounts: [localFolders] });
}

describe("WelcomeScreen", () => {
  it("shows when there is no mail account, with both choices", async () => {
    renderWithCore(<Gate />, noAccounts());
    expect(await screen.findByRole("heading", { name: "Welcome to mrvmail" })).toBeVisible();
    expect(screen.getByText("Add an email account to get started")).toBeVisible();
    expect(screen.getByRole("button", { name: "Add email account" })).toBeEnabled();
    expect(screen.getByRole("button", { name: "Use local folders only" })).toBeEnabled();
  });

  it("shows with an empty account list too", async () => {
    renderWithCore(<Gate />, createMockTransport({ accounts: [] }));
    expect(await screen.findByRole("heading", { name: "Welcome to mrvmail" })).toBeVisible();
  });

  it("stays away when a mail account exists", async () => {
    renderWithCore(<Gate />);
    expect(await screen.findByText("Tabs")).toBeVisible();
  });

  it("opens the Add Account tab", async () => {
    renderWithCore(<Gate />, noAccounts());
    fireEvent.click(await screen.findByRole("button", { name: "Add email account" }));
    expect(useTabsStore.getState().tabs).toMatchObject([{ type: "account-setup" }]);
    expect(await screen.findByText("Tabs")).toBeVisible();
    act(() => {
      useTabsStore.getState().replace(emptyTabs);
    });
    expect(await screen.findByRole("heading", { name: "Welcome to mrvmail" })).toBeVisible();
  });

  it("remembers Local Folders only, so it doesn't come back", async () => {
    const transport = noAccounts();
    const first = renderWithCore(<Gate />, transport);
    fireEvent.click(await screen.findByRole("button", { name: "Use local folders only" }));
    expect(await screen.findByText("Tabs")).toBeVisible();
    await waitFor(async () => {
      expect(await transport.settingsGet("app", "ui.welcome")).toEqual({ localFoldersOnly: true });
    });
    first.unmount();
    renderWithCore(<Gate />, transport);
    expect(await screen.findByText("Tabs")).toBeVisible();
  });
});
