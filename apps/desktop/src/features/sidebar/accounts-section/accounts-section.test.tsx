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
    expect(section).toHaveTextContent("Work");
    expect(section).not.toHaveTextContent("Local Folders");
    expect(screen.getByRole("button", { name: "Work" })).toHaveAttribute(
      "title",
      "me@work.example",
    );
  });

  it("marks an account whose sign-in stopped working and offers to sign in again", async () => {
    const revoked = {
      id: 3,
      kind: "imap",
      display_name: "Gmail",
      email: "revoked@gmail.com",
    } as const;
    const transport = createMockTransport({ accounts: [local, revoked] });
    renderWithCore(<Sidebar sections={[]} />, transport);
    await screen.findByRole("region", { name: "Accounts" });
    expect(screen.queryByRole("img", { name: "Needs sign-in" })).toBeNull();
    await act(async () => {
      await transport.accountCheckLogin(3).catch(() => undefined);
    });
    expect(await screen.findByRole("img", { name: "Needs sign-in" })).toBeVisible();
    await act(async () => {
      await transport.accountReauth(3);
    });
    await waitFor(() => {
      expect(screen.queryByRole("img", { name: "Needs sign-in" })).toBeNull();
    });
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
      expect(screen.getByRole("region", { name: "Accounts" })).toHaveTextContent("Work");
    });
  });

  it("shows a renamed account under its new name", async () => {
    const transport = createMockTransport();
    renderWithCore(<Sidebar sections={[]} />, transport);
    await screen.findByRole("button", { name: "me@larkspur.example" });
    await act(() => transport.accountRename(1, "Day job"));
    expect(await screen.findByRole("button", { name: "Day job" })).toHaveAttribute(
      "title",
      "me@larkspur.example",
    );
    expect(screen.queryByRole("button", { name: "me@larkspur.example" })).toBeNull();
  });
});

describe("AccountsSection account rows", () => {
  beforeEach(() => {
    tabRegistry.register(settingsTabType);
    useSelectedAccount.getState().select(null);
  });

  it("open the account's settings page", async () => {
    renderWithCore(<Sidebar sections={[]} />, createMockTransport({ accounts: [local, work] }));
    fireEvent.click(await screen.findByRole("button", { name: "Work" }));
    expect(useTabsStore.getState().tabs).toMatchObject([
      { type: "settings", state: { pageId: "accounts" } },
    ]);
    expect(useSelectedAccount.getState().accountId).toBe(work.id);
  });
});
