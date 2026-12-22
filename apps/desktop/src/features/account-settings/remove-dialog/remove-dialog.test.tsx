import { fireEvent, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";

import { createMockTransport } from "@/shared/core-client";
import { Toaster } from "@/shared/design-system";
import { renderWithCore } from "@/test/render-with-core";

import { AccountsPage } from "../accounts-page/accounts-page";
import { useSelectedAccount } from "../selected-account.store";

beforeEach(() => {
  useSelectedAccount.getState().select(1);
});

function renderPage() {
  const transport = createMockTransport();
  const removed: boolean[] = [];
  const remove = transport.accountRemove.bind(transport);
  transport.accountRemove = (id, options) => {
    removed.push(options.remove_credentials);
    return remove(id, options);
  };
  renderWithCore(
    <>
      <AccountsPage />
      <Toaster />
    </>,
    transport,
  );
  return { transport, removed };
}

async function openDialog() {
  fireEvent.click(await screen.findByRole("button", { name: "Remove account…" }));
  return screen.findByRole("alertdialog", { name: "Remove me@larkspur.example?" });
}

describe("RemoveDialog", () => {
  it("removes the account and its password, then says so", async () => {
    const { transport, removed } = renderPage();
    await openDialog();
    expect(screen.getByRole("checkbox", { name: "Also remove the saved password" })).toBeChecked();
    fireEvent.click(screen.getByRole("button", { name: "Remove account" }));
    expect(await screen.findByText("Account removed")).toBeVisible();
    expect(removed).toEqual([true]);
    expect((await transport.accountsList()).map((a) => a.id)).not.toContain(1);
    await waitFor(() => {
      expect(useSelectedAccount.getState().accountId).toBeNull();
    });
    expect(await screen.findByRole("region", { name: "Mail accounts" })).toBeVisible();
  });

  it("can keep the saved password", async () => {
    const { removed } = renderPage();
    await openDialog();
    fireEvent.click(screen.getByRole("checkbox", { name: "Also remove the saved password" }));
    fireEvent.click(screen.getByRole("button", { name: "Remove account" }));
    await waitFor(() => {
      expect(removed).toEqual([false]);
    });
  });

  it("cancels without removing anything", async () => {
    const { transport, removed } = renderPage();
    await openDialog();
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    await waitFor(() => {
      expect(screen.queryByRole("alertdialog")).toBeNull();
    });
    expect(removed).toEqual([]);
    expect(await transport.accountsList()).toHaveLength(2);
  });
});
