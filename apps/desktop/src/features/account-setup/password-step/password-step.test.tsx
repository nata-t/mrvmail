import { screen, waitFor } from "@testing-library/react";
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
    failure: null,
    error: null,
    busy: false,
    onSubmit: vi.fn(() => Promise.resolve()),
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

  it("explains a refused login, or the core's message", () => {
    show({ failure: { kind: "timeout" } });
    expect(screen.getByRole("alert")).toHaveTextContent("The server took too long to answer");
  });

  it("shows a failure without a stage as it came", () => {
    show({ error: "this account already exists" });
    expect(screen.getByRole("alert")).toHaveTextContent("this account already exists");
  });

  it("waits while signing in", () => {
    show({ busy: true, failure: { kind: "network" } });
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
    expect(await screen.findByText("The username or password wasn't accepted")).toBeVisible();
    await signIn("right");
    await waitFor(() => {
      expect(useAccountSetupStore.getState().step.kind).toBe("success");
    });
  });
});
