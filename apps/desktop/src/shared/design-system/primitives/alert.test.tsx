import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { Alert, AlertClose, AlertDescription, AlertTitle } from "./alert";

describe("Alert", () => {
  it("is announced, and its round close button is focusable and works", () => {
    const onDismiss = vi.fn();
    render(
      <Alert>
        <AlertTitle>Storage almost full</AlertTitle>
        <AlertDescription>You've used most of your quota.</AlertDescription>
        <AlertClose onClick={onDismiss} />
      </Alert>,
    );
    expect(screen.getByRole("alert")).toHaveClass("bg-surface-raised", "border-border-subtle");
    const close = screen.getByRole("button", { name: "Dismiss" });
    expect(close).toHaveClass("rounded-full", "focus-visible:ring-focus-ring");
    close.focus();
    expect(close).toHaveFocus();
    fireEvent.click(close);
    expect(onDismiss).toHaveBeenCalledOnce();
  });

  it("colors the icon and title in the danger variant", () => {
    render(
      <Alert variant="danger">
        <AlertTitle>Sync failed</AlertTitle>
      </Alert>,
    );
    expect(screen.getByRole("alert")).toHaveClass(
      "[&>svg]:text-danger",
      "[&>[data-slot=alert-title]]:text-danger",
    );
  });
});
