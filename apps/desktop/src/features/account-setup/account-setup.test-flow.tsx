// design-ref: account-connect | no UI: drives account-setup.tsx through its steps in component tests
import { fireEvent, screen, waitFor } from "@testing-library/react";
import { expect } from "vitest";

import { createMockTransport, type MockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { AccountSetupView } from "./account-setup";

/** Waits until `button` can be pressed, then presses it. */
export async function press(button: HTMLElement) {
  await waitFor(() => {
    expect(button).toBeEnabled();
  });
  fireEvent.click(button);
}

/** Renders the tab and submits the email step for `email`. */
export async function lookUp(email: string): Promise<MockTransport> {
  const transport = createMockTransport({ setupStepMs: 5 });
  renderWithCore(<AccountSetupView />, transport);
  fireEvent.change(screen.getByLabelText("Your name"), { target: { value: "Bo" } });
  fireEvent.change(screen.getByLabelText("Email address"), { target: { value: email } });
  await press(screen.getByRole("button", { name: "Continue" }));
  return transport;
}

/** Looks `email` up and continues from the found card to the password. */
export async function toPassword(email: string): Promise<MockTransport> {
  const transport = await lookUp(email);
  await screen.findByText("from the Thunderbird ISPDB");
  await press(await screen.findByRole("button", { name: "Continue" }));
  return transport;
}

/** Types `password` and presses Sign in. */
export async function signIn(password: string) {
  fireEvent.change(await screen.findByLabelText("Password"), { target: { value: password } });
  await press(screen.getByRole("button", { name: "Sign in" }));
}
