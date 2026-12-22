import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";

import { createMockTransport, type MockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { AccountsPage } from "../accounts-page/accounts-page";
import { useSelectedAccount } from "../selected-account.store";

beforeEach(() => {
  useSelectedAccount.getState().select(1);
});

async function serverForm(transport: MockTransport) {
  renderWithCore(<AccountsPage />, transport);
  return screen.findByRole("form", { name: "Incoming server (IMAP)" });
}

async function save(form: HTMLElement) {
  const button = within(form).getByRole("button", { name: "Save" });
  await waitFor(() => {
    expect(button).toBeEnabled();
  });
  fireEvent.click(button);
}

function field(form: HTMLElement, label: string): HTMLElement {
  return within(within(form).getByRole("group", { name: label })).getByRole("textbox");
}

describe("ServerPage", () => {
  it("shows the incoming server and saves a new port after the core checks it", async () => {
    const transport = createMockTransport();
    const form = await serverForm(transport);
    expect(field(form, "Server name")).toHaveValue("imap.larkspur.example");
    fireEvent.change(field(form, "Port"), { target: { value: "143" } });
    await save(form);
    await waitFor(async () => {
      expect((await transport.accountDetails(1)).incoming.port).toBe(143);
    });
  });

  it("keeps the old values and says why when the check fails", async () => {
    const transport = createMockTransport();
    const form = await serverForm(transport);
    fireEvent.change(field(form, "Server name"), { target: { value: "mail.nowhere.invalid" } });
    await save(form);
    expect(await within(form).findByRole("alert")).toHaveTextContent(
      /Couldn't save: Incoming server: couldn't talk to the server.*The old settings are kept/,
    );
    expect((await transport.accountDetails(1)).incoming.host).toBe("imap.larkspur.example");
  });

  it("refuses a bad port before asking the core", async () => {
    const form = await serverForm(createMockTransport());
    fireEvent.change(field(form, "Port"), { target: { value: "70000" } });
    expect(await within(form).findByText("Enter a port from 1 to 65535")).toBeVisible();
    expect(within(form).getByRole("button", { name: "Save" })).toBeDisabled();
  });

  it("saves the checking options as they change", async () => {
    const transport = createMockTransport();
    await serverForm(transport);
    fireEvent.click(screen.getByRole("switch", { name: "Allow immediate server notifications" }));
    fireEvent.keyDown(screen.getByRole("combobox", { name: "Check for new messages every" }), {
      key: "Enter",
    });
    fireEvent.click(await screen.findByRole("option", { name: "5 minutes" }));
    await waitFor(async () => {
      const { settings } = await transport.accountDetails(1);
      expect(settings["imap.use_idle"]).toBe(false);
      expect(settings["server.check_every_minutes"]).toBe(5);
    });
    expect(screen.getByRole("combobox", { name: "Trash folder" })).toBeDisabled();
  });
});
