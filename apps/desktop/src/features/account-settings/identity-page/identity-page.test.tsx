import { fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { openAccountTab } from "../account-settings.test-flow";

function field(label: string): HTMLElement {
  const row = screen.getByRole("group", { name: label });
  const input = row.querySelector("input");
  if (!input) throw new Error(`no field for ${label}`);
  return input;
}

describe("IdentityPage", () => {
  it("edits the name and Reply-To, then saves them", async () => {
    const transport = await openAccountTab("Identity");
    expect(await screen.findByRole("form", { name: "Identity" })).toBeVisible();
    expect(field("Email address")).toHaveValue("me@larkspur.example");
    fireEvent.change(field("Your name"), { target: { value: "Robin Lark" } });
    fireEvent.change(field("Reply-to address"), { target: { value: "replies@larkspur.example" } });
    const save = screen.getByRole("button", { name: "Save" });
    await waitFor(() => {
      expect(save).toBeEnabled();
    });
    fireEvent.click(save);
    await waitFor(async () => {
      const [identity] = (await transport.accountDetails(1)).identities;
      expect(identity?.name).toBe("Robin Lark");
      expect(identity?.reply_to).toBe("replies@larkspur.example");
    });
  });

  it("won't save an address without an @", async () => {
    await openAccountTab("Identity");
    await screen.findByRole("form", { name: "Identity" });
    fireEvent.change(field("Email address"), { target: { value: "robin" } });
    expect(await screen.findByText("Enter an email address like name@example.com")).toBeVisible();
    expect(screen.getByRole("button", { name: "Save" })).toBeDisabled();
  });
});
