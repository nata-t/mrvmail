// design-ref: sync-status, tooltip | no UI: tests the connection state line (10.3.6)
import { act, fireEvent, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { createMockTransport, type ConnectionState } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { ConnectionStateLine } from "./connection-state";
import { useConnectionStore } from "./connection-state.store";

const ACCOUNT = 1;

function show(state: ConnectionState) {
  act(() => {
    useConnectionStore.getState().set(ACCOUNT, state);
  });
}

describe("ConnectionStateLine", () => {
  beforeEach(() => {
    useConnectionStore.setState({ byAccount: {} });
  });

  it("says nothing before the supervisor spoke, then Live in IDLE", () => {
    renderWithCore(<ConnectionStateLine account={ACCOUNT} />);
    expect(screen.queryByText("Live")).toBeNull();
    show({ kind: "idle" });
    expect(screen.getByText("Live")).toBeTruthy();
  });

  it("counts down to the next try and retries every account at once", () => {
    const transport = createMockTransport();
    const syncNowAll = vi.spyOn(transport, "syncNowAll");
    renderWithCore(<ConnectionStateLine account={ACCOUNT} />, transport);
    show({ kind: "reconnecting", retry_at: Math.floor(Date.now() / 1000) + 32 });
    expect(screen.getByText(/Reconnecting in 3[12] s/)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Retry now" }));
    expect(syncNowAll).toHaveBeenCalledTimes(1);
  });

  it("offers Sign in again when the login was refused", () => {
    renderWithCore(<ConnectionStateLine account={ACCOUNT} />);
    show({ kind: "needs_auth" });
    expect(screen.getByText("Needs sign-in")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Sign in again" })).toBeTruthy();
  });
});
