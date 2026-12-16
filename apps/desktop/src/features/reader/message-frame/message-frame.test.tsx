import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { readFrameHeight } from "./frame-height.logic";
import { FRAME_SANDBOX, MessageFrame } from "./message-frame";
import { HEIGHT_TIMEOUT_MS } from "./use-frame-height";

function frame(): HTMLIFrameElement {
  return screen.getByTitle<HTMLIFrameElement>("Body");
}

/** Posts a message to the app window as if `source` sent it. */
function post(data: unknown, source: MessageEventSource | null) {
  act(() => {
    window.dispatchEvent(new MessageEvent("message", { data, source }));
  });
}

afterEach(() => {
  vi.useRealTimers();
});

describe("MessageFrame", () => {
  it("is sandboxed without same-origin and sends no referrer", () => {
    render(<MessageFrame src="/demo-message.html?id=1" title="Body" />);
    expect(frame().getAttribute("sandbox")).toBe(FRAME_SANDBOX);
    expect(FRAME_SANDBOX).not.toContain("allow-same-origin");
    expect(frame().getAttribute("referrerpolicy")).toBe("no-referrer");
  });

  it("takes its height from its own frame only", () => {
    const mark = vi.spyOn(performance, "mark");
    render(<MessageFrame src="/demo-message.html?id=1" title="Body" />);
    expect(frame().dataset.status).toBe("loading");

    // Another window (or the app itself) can't size the frame.
    post({ type: "mrv:frame-height", height: 900 }, window);
    post({ type: "mrv:frame-height", height: 900 }, null);
    expect(frame().style.height).toBe("0px");

    post({ type: "mrv:frame-height", height: 412.3 }, frame().contentWindow);
    expect(frame().style.height).toBe("413px");
    expect(frame().dataset.status).toBe("ready");
    post({ type: "mrv:frame-height", height: 500 }, frame().contentWindow);
    expect(frame().style.height).toBe("500px");
    expect(mark.mock.calls.filter(([name]) => name === "mrv:message-rendered")).toHaveLength(1);
  });

  it("ignores impossible heights and other messages", () => {
    render(<MessageFrame src="/demo-message.html?id=1" title="Body" />);
    for (const data of [
      { type: "mrv:frame-height", height: -1 },
      { type: "mrv:frame-height", height: 200_001 },
      { type: "mrv:frame-height", height: "300" },
      { type: "other", height: 300 },
      "mrv:frame-height",
    ]) {
      post(data, frame().contentWindow);
    }
    expect(frame().style.height).toBe("0px");
  });

  it("fails when a loaded body never reports a height", () => {
    vi.useFakeTimers();
    const onStatus = vi.fn();
    render(<MessageFrame src="/missing" title="Body" onStatus={onStatus} />);
    fireEvent.load(frame());
    act(() => {
      vi.advanceTimersByTime(HEIGHT_TIMEOUT_MS);
    });
    expect(frame().dataset.status).toBe("failed");
    expect(onStatus).toHaveBeenLastCalledWith("failed");
  });
});

describe("readFrameHeight", () => {
  it("accepts 0 to 200,000", () => {
    expect(readFrameHeight({ type: "mrv:frame-height", height: 0 })).toBe(0);
    expect(readFrameHeight({ type: "mrv:frame-height", height: 200_000 })).toBe(200_000);
    expect(readFrameHeight({ type: "mrv:frame-height", height: Number.NaN })).toBeNull();
    expect(readFrameHeight(null)).toBeNull();
  });
});
