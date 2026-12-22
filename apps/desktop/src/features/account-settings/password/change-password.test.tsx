import { fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { openAccountTab } from "../account-settings.test-flow";

describe("ChangePassword", () => {
  it("sends the new password to both servers' keychain entries and forgets it", async () => {
    const transport = await openAccountTab("Server");
    expect(await screen.findByText("Saved in your system keychain.")).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Change password" }));
    const field = screen.getByLabelText("New password");
    fireEvent.change(field, { target: { value: "correct horse" } });
    fireEvent.click(screen.getByRole("button", { name: "Save password" }));
    await waitFor(() => {
      expect(transport.savedPasswords).toEqual([11, 12]);
    });
    expect(screen.queryByLabelText("New password")).toBeNull();
    expect(document.body.innerHTML).not.toContain("correct horse");
  });

  it("does nothing with an empty field", async () => {
    const transport = await openAccountTab("Server");
    fireEvent.click(await screen.findByRole("button", { name: "Change password" }));
    fireEvent.click(screen.getByRole("button", { name: "Save password" }));
    expect(transport.savedPasswords).toEqual([]);
  });
});
