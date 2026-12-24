import { fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { createMockTransport, type AccountDetails, type Transport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { AppPasswordRow } from "./app-password-row";

/** The mock's first mail account, as if it signed in with Google. */
async function gmailAccount(transport: Transport): Promise<AccountDetails> {
  const [first] = (await transport.accountsList()).filter((a) => a.kind !== "local");
  if (!first) throw new Error("the mock has no mail account");
  const base = await transport.accountDetails(first.id);
  return {
    ...base,
    incoming: { ...base.incoming, auth: "oauth2" },
    outgoing: { ...base.outgoing, auth: "oauth2" },
  };
}

describe("AppPasswordRow", () => {
  it("saves the app password, then switches both servers to password sign-in", async () => {
    const transport = createMockTransport();
    const setPassword = vi.spyOn(transport, "accountSetPassword").mockResolvedValue(undefined);
    const update = vi.spyOn(transport, "accountUpdateServer").mockResolvedValue(undefined);
    const account = await gmailAccount(transport);
    renderWithCore(<AppPasswordRow account={account} />, transport);
    fireEvent.click(screen.getByRole("button", { name: "Use an app password instead" }));
    fireEvent.change(screen.getByLabelText("The app password from your provider"), {
      target: { value: "abcd efgh" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save and sign in" }));
    await waitFor(() => {
      expect(update).toHaveBeenCalledTimes(2);
    });
    expect(setPassword).toHaveBeenCalledWith(account.incoming.id, "abcd efgh");
    expect(update).toHaveBeenCalledWith(
      expect.objectContaining({ server_id: account.outgoing.id, auth: "password" }),
    );
  });

  it("says what went wrong and keeps the browser sign-in", async () => {
    const transport = createMockTransport();
    vi.spyOn(transport, "accountSetPassword").mockResolvedValue(undefined);
    vi.spyOn(transport, "accountUpdateServer").mockRejectedValue(
      new Error("the server refused the username or password"),
    );
    renderWithCore(<AppPasswordRow account={await gmailAccount(transport)} />, transport);
    fireEvent.click(screen.getByRole("button", { name: "Use an app password instead" }));
    fireEvent.change(screen.getByLabelText("The app password from your provider"), {
      target: { value: "wrong" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save and sign in" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("refused the username or password");
  });
});
