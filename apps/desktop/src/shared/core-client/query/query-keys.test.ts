import { describe, expect, it } from "vitest";

import { defineQueryKeys } from "./query-keys";

describe("defineQueryKeys", () => {
  const keys = defineQueryKeys("folders", {
    tree: () => [],
    counts: (folderId: number, unreadOnly: boolean) => [folderId, unreadOnly],
  });

  it("prefixes every key with the domain and the builder name", () => {
    expect(keys.all).toEqual(["folders"]);
    expect(keys.tree()).toEqual(["folders", "tree"]);
    expect(keys.counts(105, true)).toEqual(["folders", "counts", 105, true]);
  });
});
