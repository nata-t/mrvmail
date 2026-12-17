import { describe, expect, it } from "vitest";

import type { Command } from "@/shared/keyboard";

import { MAX_RECENT, pushRecent, recentCommands } from "./recent-commands.logic";

const command = (id: string): Command => ({
  id,
  title: id,
  group: "Messages",
  run: () => undefined,
});

describe("pushRecent", () => {
  it("puts the newest first, once, and keeps a few", () => {
    expect(pushRecent(["a", "b"], "c")).toEqual(["c", "a", "b"]);
    expect(pushRecent(["a", "b", "c"], "b")).toEqual(["b", "a", "c"]);
    const many = ["1", "2", "3", "4", "5"];
    expect(pushRecent(many, "6")).toEqual(["6", "1", "2", "3", "4"]);
    expect(pushRecent(many, "6")).toHaveLength(MAX_RECENT);
  });
});

describe("recentCommands", () => {
  it("keeps the order and drops commands that are gone or disabled", () => {
    const available = [command("a"), command("b")];
    expect(recentCommands(["b", "gone", "a"], available).map((c) => c.id)).toEqual(["b", "a"]);
  });
});
