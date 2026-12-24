import { fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { createMockTransport, type AccountSummary } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { AccountMenu } from "./account-menu";

const work: AccountSummary = {
  id: 1,
  kind: "imap",
  display_name: "me@larkspur.example",
  email: "me@larkspur.example",
};

async function openMenu() {
  fireEvent.keyDown(
    await screen.findByRole("button", { name: "Options for me@larkspur.example" }),
    { key: "Enter" },
  );
}

describe("AccountMenu", () => {
  it("asks the supervisor to refresh the folders", async () => {
    const transport = createMockTransport();
    const refresh = vi.spyOn(transport, "syncRefreshFolders");
    renderWithCore(<AccountMenu account={work} />, transport);
    await openMenu();
    fireEvent.click(await screen.findByRole("menuitem", { name: "Refresh folders" }));
    await waitFor(() => {
      expect(refresh).toHaveBeenCalledWith(1);
    });
  });

  it("flips imap.use_subscription for Show unsubscribed folders", async () => {
    const transport = createMockTransport();
    const set = vi.spyOn(transport, "accountSettingSet");
    renderWithCore(<AccountMenu account={work} />, transport);
    await openMenu();
    const item = await screen.findByRole("menuitemcheckbox", { name: "Show unsubscribed folders" });
    await waitFor(() => {
      expect(item).toHaveAttribute("aria-checked", "false");
    });
    fireEvent.click(item);
    await waitFor(() => {
      expect(set).toHaveBeenCalledWith(1, "imap.use_subscription", false);
    });
    await openMenu();
    expect(
      await screen.findByRole("menuitemcheckbox", { name: "Show unsubscribed folders" }),
    ).toHaveAttribute("aria-checked", "true");
  });
});
