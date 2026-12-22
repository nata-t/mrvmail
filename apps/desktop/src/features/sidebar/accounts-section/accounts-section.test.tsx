import { act, fireEvent, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";

import { accountSetupTabType } from "@/features/account-setup";
import { useSelectedAccount } from "@/features/account-settings";
import { settingsTabType } from "@/features/settings";
import { emptyTabs, tabRegistry, useTabsStore } from "@/features/tabs";
import { createMockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { Sidebar } from "../sidebar";

tabRegistry.register(accountSetupTabType);

beforeEach(() => {
  useTabsStore.getState().replace(emptyTabs);
});

const local = { id: 1, kind: "local", display_name: "Local Folders", email: null } as const;
const work = { id: 2, kind: "imap", display_name: "Work", email: "me@work.example" } as const;

describe("AccountsSection", () => {
  it("lists the mail accounts, not Local Folders", async () => {
    renderWithCore(<Sidebar sections={[]} />, createMockTransport({ accounts: [local, work] }));
    const section = await screen.findByRole("region", { name: "Accounts" });
    expect(section).toHaveTextContent("me@work.example");
    expect(section).not.toHaveTextContent("Local Folders");
  });

  it("shows only Add account without mail accounts", async () => {
    renderWithCore(<Sidebar sections={[]} />, createMockTransport({ accounts: [local] }));
    expect(await screen.findByRole("button", { name: "Add account" })).toBeVisible();
    expect(screen.queryByRole("region", { name: "Accounts" })).toBeNull();
  });

  it("opens the Add Account tab from the footer row", async () => {
    renderWithCore(<Sidebar sections={[]} />);
    fireEvent.click(await screen.findByRole("button", { name: "Add account" }));
    expect(useTabsStore.getState().tabs).toMatchObject([{ type: "account-setup" }]);
  });

  it("refetches when the core says the accounts changed", async () => {
    const accounts = [local];
    const transport = createMockTransport({ accounts });
    renderWithCore(<Sidebar sections={[]} />, transport);
    await screen.findByRole("button", { name: "Add account" });
    transport.accountsList = () => Promise.resolve([local, work]);
    act(() => {
      transport.emit({ kind: "AccountsChanged" });
    });
    await waitFor(() => {
      expect(screen.getByRole("region", { name: "Accounts" })).toHaveTextContent("me@work.example");
    });
  });
});

describe("AccountsSection account rows", () => {
  beforeEach(() => {
    tabRegistry.register(settingsTabType);
    useSelectedAccount.getState().select(null);
  });

  it("open the account's settings page", async () => {
    renderWithCore(<Sidebar sections={[]} />, createMockTransport({ accounts: [local, work] }));
    fireEvent.click(await screen.findByRole("button", { name: "me@work.example" }));
    expect(useTabsStore.getState().tabs).toMatchObject([
      { type: "settings", state: { pageId: "accounts" } },
    ]);
    expect(useSelectedAccount.getState().accountId).toBe(work.id);
  });
});
