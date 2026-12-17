import { describe, expect, it } from "vitest";

import { shortName, summarizeRecipients } from "./recipients.logic";

const ana = { name: "Ana Lee", address: "ana@x.example" };
const bo = { name: null, address: "bo@x.example" };
const me = { name: "Me Myself", address: "ME@x.example" };

describe("summarizeRecipients", () => {
  it("names two, then counts the rest", () => {
    const cc = [
      bo,
      { name: "Cy", address: "cy@x.example" },
      { name: "Di", address: "di@x.example" },
    ];
    expect(summarizeRecipients([me, ana], cc, ["me@x.example"])).toBe("To me, Ana +3");
  });

  it("counts each address once across To and Cc", () => {
    expect(summarizeRecipients([ana], [ana, bo])).toBe("To Ana, bo");
  });

  it("is empty with nobody", () => {
    expect(summarizeRecipients([], [])).toBe("");
  });

  it("shortens names to the first word, bare addresses to the local part", () => {
    expect(shortName(ana)).toBe("Ana");
    expect(shortName(bo)).toBe("bo");
  });
});
