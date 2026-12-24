import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import {
  createMockTransport,
  type AccountConfig,
  type OAuthProvider,
  type ServerConfig,
} from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { AccountSetupView } from "../account-setup";
import { useAccountSetupStore } from "../account-setup.store";
import { ConfigFound } from "./config-found";
import { LookingUp } from "./looking-up";

afterEach(() => {
  useAccountSetupStore.getState().reset();
});

const imap: ServerConfig = {
  protocol: "imap",
  host: "imap.mrv.test",
  port: 993,
  security: "tls",
  auth: "password",
  auth_alternatives: [],
  username: "bo@mrv.test",
};

const config: AccountConfig = {
  incoming: imap,
  incoming_alternatives: [],
  outgoing: { ...imap, protocol: "smtp", host: "smtp.mrv.test", port: 25, security: "none" },
  outgoing_alternatives: [],
  identity: { real_name: "Bo", email: "bo@mrv.test" },
  source: { kind: "mx" },
  display_name: "mrv.test",
  domains: ["mrv.test"],
};

function show(
  shown: AccountConfig | null,
  onChange = vi.fn(),
  provider: OAuthProvider | null = null,
) {
  const handlers = {
    onContinue: vi.fn(),
    onEditManually: vi.fn(),
    onBack: vi.fn(),
    onSignIn: vi.fn(),
    onUseAppPassword: vi.fn(),
  };
  renderWithCore(
    <ConfigFound
      config={shown}
      onChange={onChange}
      provider={provider}
      error={null}
      {...handlers}
    />,
  );
  return handlers;
}

describe("LookingUp", () => {
  it("says which domain, then which host it is trying", () => {
    const { rerender } = renderWithCore(
      <LookingUp email="bo@mrv.test" probe={null} onBack={vi.fn()} />,
    );
    expect(screen.getByRole("status")).toHaveTextContent(
      "Asking your provider and the Thunderbird ISPDB about mrv.test…",
    );
    rerender(
      <LookingUp
        email="bo@mrv.test"
        probe={{ host: "imap.mrv.test", port: 993 }}
        onBack={vi.fn()}
      />,
    );
    expect(screen.getByRole("status")).toHaveTextContent("Trying imap.mrv.test:993…");
  });
});

describe("ConfigFound", () => {
  it("shows both servers, their encryption and where they came from", () => {
    const handlers = show(config);
    expect(screen.getByText("from the domain's mail server")).toBeVisible();
    const rows = screen.getAllByRole("listitem");
    const [incoming, outgoing] = rows.map((row) => within(row));
    expect(incoming?.getByText("imap.mrv.test:993")).toBeVisible();
    expect(incoming?.getByText("SSL/TLS")).toBeVisible();
    expect(outgoing?.getByText("Outgoing · SMTP")).toBeVisible();
    expect(outgoing?.getByText("Not encrypted")).toHaveAttribute("data-variant", "danger");
    fireEvent.click(screen.getByRole("button", { name: "Continue" }));
    fireEvent.click(screen.getByRole("button", { name: "Configure manually" }));
    expect(handlers.onContinue).toHaveBeenCalled();
    expect(handlers.onEditManually).toHaveBeenCalled();
  });

  it("waits for the config before Continue", () => {
    show(null);
    expect(screen.getByRole("button", { name: "Continue" })).toBeDisabled();
  });

  it("offers the other incoming servers", () => {
    const other: ServerConfig = { ...imap, host: "mail.mrv.test", port: 143, security: "starttls" };
    show({ ...config, incoming_alternatives: [other] });
    expect(screen.getByLabelText("Incoming server")).toHaveTextContent("IMAP · imap.mrv.test:993");
  });

  it("offers Sign in with Google instead of Continue for an OAuth config", () => {
    const handlers = show({ ...config, incoming: { ...imap, auth: "oauth2" } }, vi.fn(), "google");
    expect(screen.queryByRole("button", { name: "Continue" })).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Sign in with Google" }));
    expect(handlers.onSignIn).toHaveBeenCalledOnce();
  });

  it("offers an app password instead, with the provider's advice", () => {
    const handlers = show({ ...config, incoming: { ...imap, auth: "oauth2" } }, vi.fn(), "google");
    expect(screen.getByText(/2-Step Verification/)).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Use an app password instead" }));
    expect(handlers.onUseAppPassword).toHaveBeenCalledOnce();
  });

  it("says so when this build can't sign in to the provider", () => {
    show({ ...config, incoming: { ...imap, auth: "oauth2" } });
    expect(screen.getByText(/isn't set up for/)).toBeVisible();
    expect(screen.queryByRole("button", { name: /Sign in with/ })).toBeNull();
  });
});

describe("account setup: lookup", () => {
  it("looks up a known address and shows the found config", async () => {
    renderWithCore(<AccountSetupView />, createMockTransport({ setupStepMs: 20 }));
    fireEvent.change(screen.getByLabelText("Your name"), { target: { value: "Bo" } });
    fireEvent.change(screen.getByLabelText("Email address"), {
      target: { value: "found@mrv.test" },
    });
    const next = screen.getByRole("button", { name: "Continue" });
    await waitFor(() => {
      expect(next).toBeEnabled();
    });
    fireEvent.click(next);
    expect(await screen.findByRole("heading", { name: "Looking up settings" })).toBeVisible();
    expect(await screen.findByText("from the Thunderbird ISPDB")).toBeVisible();
    expect(await screen.findByText("mail.mrv.test:993")).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Back" }));
    expect(screen.getByLabelText("Email address")).toHaveValue("found@mrv.test");
  });
});
