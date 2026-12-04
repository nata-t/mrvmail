import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { ErrorState } from "./error-state";

describe("ErrorState", () => {
  it("is announced, with the sync-error drawing by default", () => {
    render(<ErrorState title="Couldn't sync this folder" />);
    const alert = screen.getByRole("alert");
    expect(alert).toHaveAttribute("data-slot", "error-state");
    expect(alert.querySelector("[data-illustration]")).toHaveAttribute(
      "data-illustration",
      "sync-error",
    );
  });

  it("offers Try again when it can retry", () => {
    const onRetry = vi.fn();
    render(<ErrorState title="Couldn't sync" onRetry={onRetry} />);
    fireEvent.click(screen.getByRole("button", { name: "Try again" }));
    expect(onRetry).toHaveBeenCalledOnce();
  });

  it("prefers a given action over the retry button", () => {
    render(
      <ErrorState
        moment="offline"
        title="You're offline"
        onRetry={() => undefined}
        action={<a href="#settings">Network settings</a>}
      />,
    );
    expect(screen.getByRole("link", { name: "Network settings" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Try again" })).not.toBeInTheDocument();
  });
});
