import { fireEvent, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";

import { createMockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { useSelectedAccount } from "../selected-account.store";
import { AccountsPage } from "./accounts-page";

beforeEach(() => {
  useSelectedAccount.getState().select(null);
});

describe("AccountsPage", () => {
  it("lists the mail accounts and opens one", async () => {
    renderWithCore(<AccountsPage />);
    fireEvent.click(await screen.findByRole("button", { name: "Edit me@larkspur.example" }));
    expect(await screen.findByRole("heading", { name: "me@larkspur.example" })).toBeVisible();
    const tabs = screen.getByRole("tablist", { name: "Account settings" });
    expect(tabs).toHaveTextContent("ServerIdentityOutgoing serverCopies & folders");
    expect(screen.getByRole("form", { name: "Incoming server (IMAP)" })).toBeVisible();
  });

  it("goes back to the list", async () => {
    useSelectedAccount.getState().select(2);
    renderWithCore(<AccountsPage />);
    fireEvent.click(await screen.findByRole("button", { name: "All accounts" }));
    expect(await screen.findByRole("region", { name: "Mail accounts" })).toBeVisible();
    expect(useSelectedAccount.getState().accountId).toBeNull();
  });

  it("says when an account can't be read", async () => {
    useSelectedAccount.getState().select(99);
    renderWithCore(<AccountsPage />, createMockTransport());
    expect(await screen.findByText("Couldn't open this account")).toBeVisible();
    expect(screen.getByText(/no account AccountId\(99\)/)).toBeVisible();
  });
});
