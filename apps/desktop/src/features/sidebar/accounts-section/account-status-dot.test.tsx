import { act, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { createMockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { AccountStatusDot } from "./account-status-dot";
import { useAccountStatusFeed } from "./account-status.store";

function Dots() {
  useAccountStatusFeed();
  return (
    <>
      <AccountStatusDot account={1} />
      <AccountStatusDot account={2} />
    </>
  );
}

describe("AccountStatusDot", () => {
  it("shows each account's last reported state with its error", () => {
    const transport = createMockTransport();
    renderWithCore(<Dots />, transport);
    expect(screen.queryByRole("img")).not.toBeInTheDocument();
    act(() => {
      transport.emit({ kind: "AccountStatusChanged", account: 1, status: "online", error: null });
      transport.emit({
        kind: "AccountStatusChanged",
        account: 2,
        status: "offline",
        error: "network error: connection refused",
      });
    });
    expect(screen.getByRole("img", { name: "Online" })).toHaveAttribute("data-status", "online");
    expect(
      screen.getByRole("img", { name: "Offline: network error: connection refused" }),
    ).toHaveAttribute("data-status", "offline");
    act(() => {
      transport.emit({
        kind: "AccountStatusChanged",
        account: 2,
        status: "needs_auth",
        error: "the login was refused",
      });
    });
    expect(screen.getByRole("img", { name: /^Needs sign-in/ })).toBeInTheDocument();
  });
});
