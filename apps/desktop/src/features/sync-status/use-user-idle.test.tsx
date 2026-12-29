import { act, fireEvent } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { createMockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { IDLE_AFTER_MS, UserIdleReporter } from "./use-user-idle";

describe("useUserIdle", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("reports idle after ten quiet seconds and active on the next input", () => {
    const transport = createMockTransport();
    const spy = vi.spyOn(transport, "syncSetUserIdle");
    renderWithCore(<UserIdleReporter />, transport);
    act(() => {
      vi.advanceTimersByTime(IDLE_AFTER_MS - 1);
    });
    expect(spy).not.toHaveBeenCalled();
    act(() => {
      vi.advanceTimersByTime(1);
    });
    expect(spy).toHaveBeenCalledWith(true);
    fireEvent.keyDown(window, { key: "j" });
    expect(spy).toHaveBeenLastCalledWith(false);
    fireEvent.keyDown(window, { key: "k" });
    expect(spy).toHaveBeenCalledTimes(2);
    act(() => {
      vi.advanceTimersByTime(IDLE_AFTER_MS);
    });
    expect(spy).toHaveBeenLastCalledWith(true);
  });
});
