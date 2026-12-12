import { describe, expect, it } from "vitest";

import { CoreRequestError, toCoreError } from "./core-error";

describe("toCoreError", () => {
  it("unwraps a CoreRequestError and passes a CommandError through", () => {
    const error = { kind: "InvalidInput", message: "bad key" } as const;
    expect(toCoreError(new CoreRequestError(error))).toEqual(error);
    expect(toCoreError(error)).toEqual(error);
  });

  it("calls anything else a Transport error", () => {
    expect(toCoreError(new Error("IPC closed"))).toEqual({
      kind: "Transport",
      message: "IPC closed",
    });
    expect(toCoreError("boom")).toEqual({ kind: "Transport", message: "boom" });
    expect(toCoreError({ kind: "Other", message: "x" })).toEqual({
      kind: "Transport",
      message: "[object Object]",
    });
  });
});
