import { fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MOCK_WRONG_PASSWORD } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { useAccountSetupStore } from "../account-setup.store";
import { signIn, toPassword } from "../account-setup.test-flow";
import { PasswordStep, type PasswordStepProps } from "./password-step";

afterEach(() => {
  useAccountSetupStore.getState().reset();
});

function show(props: Partial<PasswordStepProps>) {
  const all: PasswordStepProps = {
    email: "bo@mrv.test",
    failed: null,
    error: null,
    busy: false,
    onSubmit: vi.fn(() => Promise.resolve()),
    onEditServers: vi.fn(),
    onBack: vi.fn(),
    ...props,
  };
  renderWithCore(<PasswordStep {...all} />);
  return all;
}

describe("PasswordStep", () => {
  it("names the account and waits for a password", async () => {
    const props = show({});
    expect(screen.getByRole("heading", { name: "bo@mrv.test" })).toBeVisible();
    expect(screen.getByRole("button", { name: "Sign in" })).toBeDisabled();
    await signIn("secret");
    await waitFor(() => {
      expect(props.onSubmit).toHaveBeenCalledWith("secret");
    });
  });

  it("explains a refused login on its server, with a way to the settings", () => {
    const props = show({
      failed: { role: "outgoing", failure: { kind: "noTlsOnPort", port: 10587 } },
    });
    const alert = screen.getByRole("alert");
    expect(alert).toHaveTextContent("Outgoing server (SMTP): this port doesn't use SSL/TLS");
    expect(alert).toHaveTextContent("Port 10587 expects STARTTLS or no encryption.");
    fireEvent.click(screen.getByRole("button", { name: "Edit server settings" }));
    expect(props.onEditServers).toHaveBeenCalledOnce();
  });

  it("shows a failure without a stage as it came", () => {
    show({ error: "this account already exists" });
    expect(screen.getByRole("alert")).toHaveTextContent("this account already exists");
    expect(screen.queryByRole("button", { name: "Edit server settings" })).toBeNull();
  });

  it("waits while signing in", () => {
    show({ busy: true, failed: { role: "incoming", failure: { kind: "network" } } });
    expect(screen.getByRole("button", { name: "Signing in…" })).toBeDisabled();
    expect(screen.getByLabelText("Password")).toBeDisabled();
    expect(screen.queryByRole("alert")).toBeNull();
    expect(screen.queryByRole("button", { name: "Back" })).toBeNull();
  });
});

describe("account setup: signing in", () => {
  it("shows the refusal of a wrong password and lets the user try again", async () => {
    await toPassword("found@mrv.test");
    await signIn(MOCK_WRONG_PASSWORD);
    expect(
      await screen.findByText("Incoming server (IMAP): the username or password wasn't accepted"),
    ).toBeVisible();
    await signIn("right");
    await waitFor(() => {
      expect(useAccountSetupStore.getState().step.kind).toBe("success");
    });
  });

  it("goes back to the manual form with the tried settings", async () => {
    await toPassword("found@mrv.test");
    await signIn(MOCK_WRONG_PASSWORD);
    fireEvent.click(await screen.findByRole("button", { name: "Edit server settings" }));
    const hosts = await screen.findAllByLabelText("Hostname");
    expect(hosts[0]).toHaveValue("mail.mrv.test");
  });
});
