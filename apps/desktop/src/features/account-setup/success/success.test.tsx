import { fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { emptyTabs, tabRegistry, useTabsStore } from "@/features/tabs";

import { accountSetupTabType } from "../account-setup-tab.definition";
import { useAccountSetupStore } from "../account-setup.store";
import { signIn, toPassword } from "../account-setup.test-flow";

tabRegistry.register(accountSetupTabType);
tabRegistry.register({ ...accountSetupTabType, type: "mail", maxTabs: 9 });

beforeEach(() => {
  useTabsStore.getState().replace(emptyTabs);
  useTabsStore.getState().open({ type: "mail", state: {} });
  useTabsStore.getState().open({ type: "account-setup", state: {} });
});

afterEach(() => {
  useAccountSetupStore.getState().reset();
});

describe("Success", () => {
  it("says the account is ready and saves it in the account list", async () => {
    const transport = await toPassword("found@mrv.test");
    await signIn("secret");
    expect(await screen.findByRole("heading", { name: "found@mrv.test is ready" })).toBeVisible();
    const accounts = await transport.accountsList();
    expect(accounts.at(-1)).toMatchObject({ email: "found@mrv.test" });
  });

  it("opens the inbox by closing the setup tab", async () => {
    await toPassword("found@mrv.test");
    await signIn("secret");
    fireEvent.click(await screen.findByRole("button", { name: "Open inbox" }));
    const { tabs, activeId } = useTabsStore.getState();
    expect(tabs.map((tab) => tab.type)).toEqual(["mail"]);
    expect(activeId).toBe(tabs[0]?.id);
  });

  it("starts over for another account", async () => {
    await toPassword("found@mrv.test");
    await signIn("secret");
    fireEvent.click(await screen.findByRole("button", { name: "Add another account" }));
    await waitFor(() => {
      expect(screen.getByLabelText("Email address")).toHaveValue("");
    });
  });
});
