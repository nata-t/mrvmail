import { renderHook } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { useSavedResize } from "./use-saved-resize";

describe("useSavedResize", () => {
  it("saves the last size only after a change the user made", () => {
    const save = vi.fn();
    const { result } = renderHook(() => useSavedResize(save));
    result.current.onResize({ inPixels: 300 });
    result.current.onResize({ inPixels: 280 });
    result.current.onLayoutChanged({}, { isUserInteraction: false });
    expect(save).not.toHaveBeenCalled();
    result.current.onLayoutChanged({}, { isUserInteraction: true });
    expect(save).toHaveBeenCalledExactlyOnceWith(280);
  });

  it("saves nothing before the panel has reported a size", () => {
    const save = vi.fn();
    const { result } = renderHook(() => useSavedResize(save));
    result.current.onLayoutChanged({}, { isUserInteraction: true });
    expect(save).not.toHaveBeenCalled();
  });
});
