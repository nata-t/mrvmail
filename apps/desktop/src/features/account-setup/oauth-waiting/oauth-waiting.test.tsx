import { fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { createMockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { AccountSetupView } from "../account-setup";
import { useAccountSetupStore } from "../account-setup.store";
import type { OAuthWaitingStep } from "../account-setup.types";
import { OAuthWaiting } from "./oauth-waiting";

afterEach(() => {
  useAccountSetupStore.getState().reset();
});

function step(patch: Partial<OAuthWaitingStep> = {}): OAuthWaitingStep {
  return {
    kind: "oauth-waiting",
    provider: "google",
    reopenAt: 0,
    verifying: false,
    issue: null,
    ...patch,
  };
}

function show(shown: OAuthWaitingStep) {
  const handlers = { onReopen: vi.fn(), onCancel: vi.fn() };
  renderWithCore(<OAuthWaiting step={shown} {...handlers} />);
  return handlers;
}

describe("OAuthWaiting", () => {
  it("asks to continue in the browser, with Cancel and Open again", () => {
    const handlers = show(step());
    expect(screen.getByRole("heading", { name: "Continue in your browser" })).toBeVisible();
    expect(screen.getByText("Sign in to Google in the window that opened")).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Open the browser again" }));
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(handlers.onReopen).toHaveBeenCalledOnce();
    expect(handlers.onCancel).toHaveBeenCalledOnce();
  });

  it("keeps Open again off until the cooldown ends", async () => {
    show(step({ reopenAt: Date.now() + 150 }));
    const again = screen.getByRole("button", { name: "Open the browser again" });
    expect(again).toBeDisabled();
    await waitFor(() => {
      expect(again).toBeEnabled();
    });
  });

  it("shows the checking state with both buttons off", () => {
    show(step({ verifying: true }));
    expect(screen.getByText("Checking the sign-in…")).toBeVisible();
    expect(screen.getByRole("button", { name: "Cancel" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Open the browser again" })).toBeDisabled();
  });

  it("explains a denied consent and a refused login inline", () => {
    show(step({ issue: { kind: "browser", failure: { kind: "denied" } } }));
    expect(screen.getByRole("heading", { name: "The sign-in didn't finish" })).toBeVisible();
    expect(screen.getByRole("alert")).toHaveTextContent("Access wasn't allowed");
  });
});

async function signInAs(email: string) {
  renderWithCore(<AccountSetupView />, createMockTransport({ setupStepMs: 10 }));
  fireEvent.change(screen.getByLabelText("Your name"), { target: { value: "Bo" } });
  fireEvent.change(screen.getByLabelText("Email address"), { target: { value: email } });
  const next = screen.getByRole("button", { name: "Continue" });
  await waitFor(() => {
    expect(next).toBeEnabled();
  });
  fireEvent.click(next);
  fireEvent.click(await screen.findByRole("button", { name: /Sign in with/ }));
}

describe("account setup: browser sign-in", () => {
  it("signs in with Google and saves the account", async () => {
    await signInAs("bo@gmail.com");
    expect(await screen.findByRole("heading", { name: "Continue in your browser" })).toBeVisible();
    expect(await screen.findByRole("heading", { name: "bo@gmail.com is ready" })).toBeVisible();
  });

  it("shows a denied consent and goes back to the card on Cancel", async () => {
    await signInAs("denied@outlook.com");
    expect(await screen.findByText("Access wasn't allowed")).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(await screen.findByRole("button", { name: "Sign in with Microsoft" })).toBeVisible();
  });
});
