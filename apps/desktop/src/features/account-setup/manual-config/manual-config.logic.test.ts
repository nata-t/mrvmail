import { describe, expect, it } from "vitest";

import { configOf, formValuesOf, isComplete } from "./manual-config.logic";

const identity = { email: "bo@mrv.test", realName: "Bo" };

describe("manual config", () => {
  it("starts empty with the address as username", () => {
    const values = formValuesOf(null, "bo@mrv.test");
    expect(values.incoming).toEqual({
      host: "",
      port: "",
      security: "tls",
      auth: "password",
      username: "bo@mrv.test",
    });
    expect(isComplete(values)).toBe(false);
  });

  it("sends an empty port as 0, to detect it", () => {
    const values = formValuesOf(null, "bo@mrv.test");
    values.incoming.host = " imap.mrv.test ";
    const config = configOf(values, identity);
    expect(config.incoming).toMatchObject({ protocol: "imap", host: "imap.mrv.test", port: 0 });
    expect(config.outgoing).toMatchObject({ protocol: "smtp", host: "", port: 0 });
    expect(config).toMatchObject({ source: { kind: "user" }, domains: ["mrv.test"] });
    expect(config.identity).toEqual({ real_name: "Bo", email: "bo@mrv.test" });
  });

  it("round-trips a config and is complete once every side has host, port and username", () => {
    const values = formValuesOf(null, "bo@mrv.test");
    values.incoming = { ...values.incoming, host: "imap.mrv.test", port: "993" };
    values.outgoing = {
      ...values.outgoing,
      host: "smtp.mrv.test",
      port: "587",
      security: "starttls",
    };
    expect(isComplete(values)).toBe(true);
    const config = configOf(values, identity);
    expect(formValuesOf(config, "x")).toEqual(values);
  });
});
