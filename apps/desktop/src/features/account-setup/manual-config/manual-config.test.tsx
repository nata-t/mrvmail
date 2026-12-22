import { fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { createMockTransport, type MockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { AccountSetupView } from "../account-setup";
import { useAccountSetupStore } from "../account-setup.store";

afterEach(() => {
  useAccountSetupStore.getState().reset();
});

function type(label: string, value: string) {
  fireEvent.change(screen.getByLabelText(label), { target: { value } });
}

function typeIn(fieldset: string, label: string, value: string) {
  const group = screen.getByRole("group", { name: fieldset });
  const field = group.querySelector(`input[id$="-${label}"]`);
  if (!field) throw new Error(`no ${label} in ${fieldset}`);
  fireEvent.change(field, { target: { value } });
}

/** Runs the lookup for an address nothing is found for. */
async function notFound(): Promise<MockTransport> {
  const transport = createMockTransport({ setupStepMs: 5 });
  renderWithCore(<AccountSetupView />, transport);
  type("Your name", "Bo");
  type("Email address", "nobody@example.invalid");
  const next = screen.getByRole("button", { name: "Continue" });
  await waitFor(() => {
    expect(next).toBeEnabled();
  });
  fireEvent.click(next);
  await screen.findByText("Couldn't find settings for example.invalid");
  return transport;
}

const INCOMING = "Incoming server (IMAP)";
const OUTGOING = "Outgoing server (SMTP)";

describe("ManualConfig", () => {
  it("says nothing was found, then offers the form", async () => {
    await notFound();
    fireEvent.click(screen.getByRole("button", { name: "Configure manually" }));
    expect(screen.getByRole("group", { name: INCOMING })).toBeVisible();
    expect(screen.getByRole("group", { name: OUTGOING })).toBeVisible();
    expect(screen.getByRole("button", { name: "Continue" })).toBeDisabled();
    expect(screen.getAllByLabelText("Username")[0]).toHaveValue("nobody@example.invalid");
  });

  it("continues to the password once both servers are complete", async () => {
    await notFound();
    fireEvent.click(screen.getByRole("button", { name: "Configure manually" }));
    typeIn(INCOMING, "host", "imap.example.invalid");
    typeIn(INCOMING, "port", "993");
    typeIn(OUTGOING, "host", "smtp.example.invalid");
    typeIn(OUTGOING, "port", "70000");
    expect(await screen.findByText(/Enter a port from 1 to 65535/)).toBeVisible();
    typeIn(OUTGOING, "port", "587");
    const next = screen.getByRole("button", { name: "Continue" });
    await waitFor(() => {
      expect(next).toBeEnabled();
    });
    fireEvent.click(next);
    await waitFor(() => {
      expect(useAccountSetupStore.getState().step.kind).toBe("password");
    });
    // 587 can't be SSL/TLS, so the default SSL/TLS became STARTTLS.
    expect(useAccountSetupStore.getState().config?.outgoing).toMatchObject({
      host: "smtp.example.invalid",
      port: 587,
      security: "starttls",
    });
  });

  it("keeps Connection security as chosen on a port that isn't standard", async () => {
    await notFound();
    fireEvent.click(screen.getByRole("button", { name: "Configure manually" }));
    typeIn(OUTGOING, "port", "587");
    const security = () =>
      screen.getByRole("group", { name: OUTGOING }).querySelector("#setup-outgoing-security");
    await waitFor(() => {
      expect(security()).toHaveTextContent("STARTTLS");
    });
    typeIn(OUTGOING, "port", "465");
    await waitFor(() => {
      expect(security()).toHaveTextContent("SSL/TLS");
    });
    typeIn(OUTGOING, "port", "10587");
    expect(security()).toHaveTextContent("SSL/TLS");
  });

  it("re-tests typed hosts with an empty port as 0, then shows what answered", async () => {
    const transport = await notFound();
    const retest = vi.spyOn(transport, "accountSetupRetest");
    fireEvent.click(screen.getByRole("button", { name: "Configure manually" }));
    typeIn(INCOMING, "host", "in.example.invalid");
    typeIn(OUTGOING, "host", "out.example.invalid");
    fireEvent.click(screen.getByRole("button", { name: "Re-test" }));
    expect(await screen.findByText("by trying common settings")).toBeVisible();
    expect(screen.getByText("in.example.invalid:993")).toBeVisible();
    expect(retest.mock.calls[0]?.[1].incoming).toMatchObject({
      host: "in.example.invalid",
      port: 0,
    });
  });

  it("returns to the form with a notice when the re-test finds nothing", async () => {
    await notFound();
    fireEvent.click(screen.getByRole("button", { name: "Configure manually" }));
    fireEvent.click(screen.getByRole("button", { name: "Re-test" }));
    expect(await screen.findByText(/No server answered with these settings/)).toBeVisible();
    expect(screen.getByRole("group", { name: INCOMING })).toBeVisible();
  });
});
