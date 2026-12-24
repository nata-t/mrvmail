import { fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { createMockTransport, type AccountDetails, type Transport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { SignInAgainRow, TestConnectionRow } from "./sign-in-rows";

const revoked = { id: 3, kind: "imap", display_name: "Gmail", email: "revoked@gmail.com" } as const;

async function details(transport: Transport): Promise<AccountDetails> {
  return transport.accountDetails(3);
}

describe("TestConnectionRow", () => {
  it("reports a revoked sign-in", async () => {
    const transport = createMockTransport({ accounts: [revoked] });
    renderWithCore(<TestConnectionRow account={await details(transport)} />, transport);
    fireEvent.click(screen.getByRole("button", { name: "Test connection" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("expired or was revoked");
  });
});

describe("SignInAgainRow", () => {
  it("says the sign-in stopped working, and signs in again on click", async () => {
    const transport = createMockTransport({ accounts: [revoked] });
    const reauth = vi.spyOn(transport, "accountReauth");
    await transport.accountCheckLogin(3).catch(() => undefined);
    renderWithCore(<SignInAgainRow account={await details(transport)} />, transport);
    expect(await screen.findByText(/stopped working/)).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Sign in again" }));
    await waitFor(() => {
      expect(reauth).toHaveBeenCalledWith(3);
    });
  });
});
