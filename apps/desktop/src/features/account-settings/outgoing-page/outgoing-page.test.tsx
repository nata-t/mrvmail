import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { openAccountTab } from "../account-settings.test-flow";

describe("OutgoingPage", () => {
  it("shows the SMTP server and saves its description on blur", async () => {
    const transport = await openAccountTab("Outgoing server");
    const form = await screen.findByRole("form", { name: "Outgoing server (SMTP)" });
    const host = within(within(form).getByRole("group", { name: "Server name" })).getByRole(
      "textbox",
    );
    expect(host).toHaveValue("smtp.larkspur.example");
    const description = within(screen.getByRole("group", { name: "Description" })).getByRole(
      "textbox",
    );
    expect(description).toHaveAttribute("placeholder", "smtp.larkspur.example");
    fireEvent.change(description, { target: { value: "Work mail" } });
    fireEvent.blur(description);
    await waitFor(async () => {
      expect((await transport.accountDetails(1)).settings["smtp.description"]).toBe("Work mail");
    });
  });
});
