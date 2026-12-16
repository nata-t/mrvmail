import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { createMockTransport, type ViewOptions } from "@/shared/core-client";

import { createViewLeases } from "./view-lease.logic";

const spec = { kind: "Folder", value: 105 } as const;
const options: ViewOptions = { sort: "Date", descending: true, grouping: "Unthreaded" };

function setup() {
  const transport = createMockTransport();
  const open = vi.spyOn(transport, "openView");
  const close = vi.spyOn(transport, "closeView");
  return { leases: createViewLeases(transport), open, close };
}

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

describe("view leases", () => {
  it("give a list that remounts at once the view it just released", async () => {
    const { leases, open, close } = setup();
    const first = leases.acquire(spec, options);
    first.release();
    const second = leases.acquire(spec, options);
    expect(await second.handle).toBe(await first.handle);
    await vi.runAllTimersAsync();
    expect(open).toHaveBeenCalledOnce();
    expect(close).not.toHaveBeenCalled();
  });

  it("close a released view after the tick", async () => {
    const { leases, close } = setup();
    const lease = leases.acquire(spec, options);
    lease.release();
    lease.release();
    await vi.runAllTimersAsync();
    expect(close).toHaveBeenCalledOnce();
    expect(close).toHaveBeenCalledWith(await lease.handle);
  });

  it("never share a view another list is using", async () => {
    const { leases, open } = setup();
    const a = leases.acquire(spec, options);
    const b = leases.acquire(spec, options);
    expect(await b.handle).not.toBe(await a.handle);
    expect(open).toHaveBeenCalledTimes(2);
  });

  it("open a new view when the options differ", async () => {
    const { leases, open } = setup();
    leases.acquire(spec, options).release();
    leases.acquire(spec, { ...options, sort: "Subject" });
    await vi.runAllTimersAsync();
    expect(open).toHaveBeenCalledTimes(2);
  });
});
