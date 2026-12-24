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

  it("picks a copies folder from the account's own folders", async () => {
    const transport = await openAccountTab("Copies & folders");
    for (const name of ["Sent folder", "Archives folder", "Drafts folder", "Templates folder"]) {
      expect(await screen.findByRole("combobox", { name })).toBeEnabled();
    }
    const sent = screen.getByRole("combobox", { name: "Sent folder" });
    expect(sent).toHaveTextContent("Sent on this account");
    fireEvent.keyDown(sent, { key: "Enter" });
    fireEvent.click(await screen.findByRole("option", { name: /Launch/ }));
    await waitFor(async () => {
      const settings = (await transport.accountDetails(1)).identities[0]?.settings;
      expect(settings?.["copies.fcc_folder"]).toBe("Projects/Launch");
    });
    expect(screen.getByRole("combobox", { name: "Sent folder" })).toHaveTextContent("Launch");
  });
});
