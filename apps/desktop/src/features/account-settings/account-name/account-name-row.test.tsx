import { fireEvent, screen, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";

import { createMockTransport } from "@/shared/core-client";
import { Toaster } from "@/shared/design-system";
import { renderWithCore } from "@/test/render-with-core";

import { AccountsPage } from "../accounts-page/accounts-page";
import { useSelectedAccount } from "../selected-account.store";
import { accountTitle } from "./account-name.logic";

beforeEach(() => {
  useSelectedAccount.getState().select(1);
});

async function nameField() {
  const transport = createMockTransport();
  renderWithCore(
    <>
      <AccountsPage />
      <Toaster />
    </>,
    transport,
  );
  const row = await screen.findByRole("group", { name: "Account name" });
  expect(row).toHaveAccessibleDescription(
    "Shown in the sidebar. Leave empty to use the email address.",
  );
  return { transport, field: within(row).getByRole("textbox") };
}

function type(field: HTMLElement, value: string) {
  fireEvent.change(field, { target: { value } });
  fireEvent.keyDown(field, { key: "Enter" });
  fireEvent.blur(field);
}

describe("AccountNameRow", () => {
  it("renames the account, then shows the address under the new name", async () => {
    const { transport, field } = await nameField();
    expect(field).toHaveValue("me@larkspur.example");
    type(field, "  Day job ");
    expect(await screen.findByRole("heading", { name: "Day job" })).toBeVisible();
    expect(screen.getByText("me@larkspur.example")).toBeVisible();
    const roots = await transport.listFolders();
    expect(roots.find((root) => root.account_id === 1)?.name).toBe("Day job");
  });

  it("goes back to the address when the name is cleared", async () => {
    const { transport, field } = await nameField();
    await transport.accountRename(1, "Day job");
    expect(await screen.findByRole("heading", { name: "Day job" })).toBeVisible();
    type(screen.getByRole("textbox", { name: "Account name" }), "");
    expect(await screen.findByRole("heading", { name: "me@larkspur.example" })).toBeVisible();
    expect(field).toHaveAttribute("placeholder", "me@larkspur.example");
  });

  it("says why a name was refused", async () => {
    const { field } = await nameField();
    type(field, "x".repeat(101));
    expect(await screen.findByText(/longer than 100 characters/)).toBeVisible();
    expect(screen.getByRole("heading", { name: "me@larkspur.example" })).toBeVisible();
  });
});

describe("accountTitle", () => {
  it("adds the address only when the name differs", () => {
    const named = { display_name: "Work", email: "me@work.example" };
    expect(accountTitle(named)).toEqual({ name: "Work", address: "me@work.example" });
    const plain = { display_name: "me@work.example", email: "me@work.example" };
    expect(accountTitle(plain)).toEqual({ name: "me@work.example", address: null });
    const local = { display_name: "Local Folders", email: null };
    expect(accountTitle(local)).toEqual({ name: "Local Folders", address: null });
  });
});
