import { describe, expect, it } from "vitest";

import { attachmentPath, contentUrl, messageBodyPath, messagePartPath } from "./content-url";

describe("content URLs", () => {
  it("builds the paths the core's ContentRoute reads", () => {
    expect(messageBodyPath(7, { theme: "dark", version: 3 })).toBe("message/7/body?theme=dark&v=3");
    expect(messageBodyPath(7, { theme: "light" })).toBe("message/7/body?theme=light");
    expect(messagePartPath(7, "2$.1")).toBe("message/7/part/2%24.1");
    expect(attachmentPath(12)).toBe("attachment/12");
  });

  it("uses Tauri's Linux form of the custom scheme", () => {
    expect(contentUrl("message/7/body?theme=light")).toBe(
      "mrv://localhost/message/7/body?theme=light",
    );
  });
});
