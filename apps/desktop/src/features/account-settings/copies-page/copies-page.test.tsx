import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { openAccountTab } from "../account-settings.test-flow";

describe("CopiesPage", () => {
  it("saves the copies switches and lists as they change", async () => {
    const transport = await openAccountTab("Copies & folders");
    fireEvent.click(await screen.findByRole("switch", { name: "Bcc myself" }));
    const cc = within(screen.getByRole("group", { name: "Cc these addresses" })).getByRole(
      "textbox",
    );
    fireEvent.change(cc, { target: { value: "team@larkspur.example" } });
    fireEvent.keyDown(cc, { key: "Enter" });
    fireEvent.blur(cc);
    await waitFor(async () => {
      const settings = (await transport.accountDetails(1)).identities[0]?.settings;
      expect(settings?.["copies.bcc_self"]).toBe(true);
      expect(settings?.["copies.cc_list"]).toBe("team@larkspur.example");
    });
  });

  it("shows the folders, but can't pick them yet", async () => {
    await openAccountTab("Copies & folders");
    for (const name of ["Sent folder", "Archives folder", "Drafts folder", "Templates folder"]) {
      expect(await screen.findByRole("combobox", { name })).toBeDisabled();
    }
    expect(screen.getByRole("combobox", { name: "Sent folder" })).toHaveTextContent(
      "Sent on this account",
    );
  });
});
