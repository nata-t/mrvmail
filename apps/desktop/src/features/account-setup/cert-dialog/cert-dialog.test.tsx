import { fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MOCK_CERT_SHA256 } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { useAccountSetupStore } from "../account-setup.store";
import type { CertificateFailure } from "../account-setup.types";
import { signIn, toPassword } from "../account-setup.test-flow";
import { CertDialog } from "./cert-dialog";

afterEach(() => {
  useAccountSetupStore.getState().reset();
});

const failure: CertificateFailure = {
  kind: "certificate",
  host: "mail.mrv.test",
  port: 993,
  issue: "expired",
  sha256: "AB:CD:EF",
  overridable: true,
};

describe("CertDialog", () => {
  it("shows the server, why it was refused and the fingerprint", () => {
    const [onTrust, onCancel] = [vi.fn(), vi.fn()];
    renderWithCore(<CertDialog failure={failure} onTrust={onTrust} onCancel={onCancel} />);
    const dialog = screen.getByRole("dialog", { name: "Trust this server's certificate?" });
    expect(dialog).toHaveTextContent("The certificate of mail.mrv.test:993 has expired.");
    expect(screen.getByText("AB:CD:EF")).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Trust this certificate" }));
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onTrust).toHaveBeenCalled();
    expect(onCancel).toHaveBeenCalled();
  });
});

describe("account setup: a self-signed certificate", () => {
  it("asks, then signs in again once trusted", async () => {
    await toPassword("selfsigned@mrv.test");
    await signIn("secret");
    expect(await screen.findByText(MOCK_CERT_SHA256)).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Trust this certificate" }));
    await waitFor(() => {
      expect(useAccountSetupStore.getState().step.kind).toBe("success");
    });
  });

  it("returns to the password with the reason when not trusted", async () => {
    await toPassword("selfsigned@mrv.test");
    await signIn("secret");
    fireEvent.click(await screen.findByRole("button", { name: "Cancel" }));
    expect(
      await screen.findByText("Incoming server (IMAP): the certificate isn't trusted"),
    ).toBeVisible();
  });
});
