import { describe, expect, it } from "vitest";

import {
  configOf,
  formValuesOf,
  isComplete,
  portForSecurity,
  securityForPort,
} from "./manual-config.logic";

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

// Ported from `#adjustSSLToPort` and `#adjustPortToSSLAndProtocol` in
// Thunderbird's email-manual-incoming-form.mjs and -outgoing-form.mjs.
describe("manual config: port and connection security", () => {
  it("switches security when a standard port can't work with it", () => {
    expect(securityForPort("outgoing", "587", "tls")).toBe("starttls");
    expect(securityForPort("outgoing", "25", "tls")).toBe("starttls");
    expect(securityForPort("outgoing", "465", "starttls")).toBe("tls");
    expect(securityForPort("outgoing", "465", "none")).toBe("tls");
    expect(securityForPort("incoming", "143", "tls")).toBe("starttls");
    expect(securityForPort("incoming", "993", "none")).toBe("tls");
  });

  it("leaves security that works on the port, and unknown ports, alone", () => {
    expect(securityForPort("outgoing", "587", "none")).toBe("none");
    expect(securityForPort("incoming", "143", "starttls")).toBe("starttls");
    expect(securityForPort("outgoing", "10587", "tls")).toBe("tls");
    expect(securityForPort("incoming", "10993", "starttls")).toBe("starttls");
    expect(securityForPort("outgoing", "", "tls")).toBe("tls");
  });

  it("moves a standard or empty port to the one the security uses", () => {
    expect(portForSecurity("incoming", "143", "tls")).toBe("993");
    expect(portForSecurity("incoming", "993", "starttls")).toBe("143");
    expect(portForSecurity("incoming", "", "none")).toBe("143");
    expect(portForSecurity("outgoing", "587", "tls")).toBe("465");
    expect(portForSecurity("outgoing", "465", "starttls")).toBe("587");
    expect(portForSecurity("outgoing", "", "starttls")).toBe("587");
  });

  it("keeps a port the user typed that isn't standard, and 25 for STARTTLS", () => {
    expect(portForSecurity("outgoing", "10587", "tls")).toBe("10587");
    expect(portForSecurity("incoming", "10993", "starttls")).toBe("10993");
    expect(portForSecurity("outgoing", "25", "starttls")).toBe("25");
    expect(portForSecurity("outgoing", "25", "none")).toBe("25");
  });
});
