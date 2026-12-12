import { describe, expect, it } from "vitest";
import { z } from "zod";

import { parseSetting } from "./setting-parse.logic";

const schema = z.object({ vertical: z.array(z.number()) });
const fallback = { vertical: [20, 30, 50] };

describe("parseSetting", () => {
  it("passes a value that fits", () => {
    expect(parseSetting({ vertical: [1, 2] }, schema, fallback)).toEqual({
      value: { vertical: [1, 2] },
      problem: null,
    });
  });

  it("treats missing as the fallback with no problem", () => {
    expect(parseSetting(null, schema, fallback)).toEqual({ value: fallback, problem: null });
    expect(parseSetting(undefined, schema, fallback)).toEqual({ value: fallback, problem: null });
  });

  it("names where a bad value went wrong", () => {
    const parsed = parseSetting({ vertical: ["wide"] }, schema, fallback);
    expect(parsed.value).toBe(fallback);
    expect(parsed.problem).toMatch(/at vertical\.0$/);
  });
});
