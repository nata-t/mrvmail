import { fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { createMockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { AccountSetupView } from "../account-setup";
import { useAccountSetupStore } from "../account-setup.store";
import { EmailStep } from "./email-step";

afterEach(() => {
  useAccountSetupStore.getState().reset();
});

function type(label: string, value: string) {
  const field = screen.getByLabelText(label);
  fireEvent.change(field, { target: { value } });
  fireEvent.blur(field);
}

const blank = { email: "", realName: "" };

describe("EmailStep", () => {
  it("keeps Continue disabled until the name and address are valid", async () => {
    renderWithCore(<EmailStep defaults={blank} error={null} onSubmit={vi.fn()} />);
    const next = screen.getByRole("button", { name: "Continue" });
    expect(next).toBeDisabled();
    type("Your name", "Bo");
    type("Email address", "bo@");
    expect(await screen.findByText("Enter an address like name@example.com")).toBeVisible();
    expect(next).toBeDisabled();
    type("Email address", "bo@mrv.test");
    await waitFor(() => {
      expect(next).toBeEnabled();
    });
    expect(screen.getByText("We'll look up the server settings for you.")).toBeVisible();
  });

  it("keeps what was typed and shows the core's refusal", () => {
    const defaults = { email: "bo@mrv.test", realName: "Bo" };
    renderWithCore(<EmailStep defaults={defaults} error="not an address" onSubmit={vi.fn()} />);
    expect(screen.getByLabelText("Email address")).toHaveValue("bo@mrv.test");
    expect(screen.getByRole("alert")).toHaveTextContent("not an address");
  });

  it("starts the lookup in the core on Continue", async () => {
    const transport = createMockTransport({ setupStepMs: 50 });
    const start = vi.spyOn(transport, "accountSetupStart");
    renderWithCore(<AccountSetupView />, transport);
    type("Your name", " Bo ");
    type("Email address", "bo@mrv.test");
    const next = screen.getByRole("button", { name: "Continue" });
    await waitFor(() => {
      expect(next).toBeEnabled();
    });
    fireEvent.click(next);
    await waitFor(() => {
      expect(useAccountSetupStore.getState().step.kind).not.toBe("email");
    });
    expect(start).toHaveBeenCalledWith("bo@mrv.test", "Bo");
  });
});
