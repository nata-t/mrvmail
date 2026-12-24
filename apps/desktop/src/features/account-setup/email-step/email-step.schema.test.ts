import { describe, expect, it } from "vitest";

import { emailStepSchema } from "./email-step.schema";

const accepts = (email: string) => emailStepSchema.safeParse({ realName: "Bo", email }).success;

describe("emailStepSchema", () => {
  it("takes ordinary addresses, international domains included", () => {
    expect(accepts("ann@gmail.com")).toBe(true);
    expect(accepts(" ann.lee+tag@mail.example.co.uk ")).toBe(true);
    expect(accepts("ann@bücher.de")).toBe(true);
  });

  it("refuses a trailing dot and other broken domains", () => {
    expect(accepts("ann@gmail.com.")).toBe(false);
    expect(accepts("ann@gmail..com")).toBe(false);
    expect(accepts("ann@-gmail.com")).toBe(false);
    expect(accepts("ann@gmail")).toBe(false);
    expect(accepts("ann lee@gmail.com")).toBe(false);
  });
});
