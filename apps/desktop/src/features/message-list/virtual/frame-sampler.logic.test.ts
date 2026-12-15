import { describe, expect, it } from "vitest";

import { meetsB4, startFrameSampler, summarizeFrames } from "./frame-sampler.logic";

describe("frame sampler", () => {
  it("averages fps and finds the worst frame", () => {
    const stats = summarizeFrames([16.7, 16.7, 16.6, 50, 16.7]);
    // 5 frames in 116.7 ms.
    expect(stats).toEqual({ frames: 5, avgFps: 42.8, worstMs: 50, slowFrames: 1 });
    expect(meetsB4(stats)).toBe(false);
  });

  it("passes a steady 60 fps run", () => {
    const stats = summarizeFrames(Array.from({ length: 600 }, () => 16.67));
    expect(stats.avgFps).toBe(60);
    expect(meetsB4(stats)).toBe(true);
  });

  it("handles an empty run", () => {
    expect(summarizeFrames([])).toEqual({ frames: 0, avgFps: 0, worstMs: 0, slowFrames: 0 });
  });

  it("records the gaps between callbacks until stopped", () => {
    const queue: ((time: number) => void)[] = [];
    let requests = 0;
    let cancelled = -1;
    const stop = startFrameSampler(
      (callback) => {
        queue.push(callback);
        requests += 1;
        return requests;
      },
      (handle) => {
        cancelled = handle;
      },
    );
    for (const time of [0, 16, 33, 60]) queue.shift()?.(time);
    expect(stop()).toEqual([16, 17, 27]);
    expect(cancelled).toBe(5);
  });
});
