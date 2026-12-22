import { afterEach, describe, expect, it } from "vitest";

import { useAccountSetupStore } from "./account-setup.store";

afterEach(() => {
  useAccountSetupStore.getState().reset();
});

describe("account setup store", () => {
  it("moves through the steps the logic allows", () => {
    const store = useAccountSetupStore;
    store.getState().lookupStarted({ email: "bo@mrv.test", realName: "Bo", setupId: 4 });
    store.getState().applyStage(4, { kind: "notFound" });
    expect(store.getState().step.kind).toBe("manual-config");
    store.getState().back();
    expect(store.getState()).toMatchObject({ step: { kind: "email" }, email: "bo@mrv.test" });
  });

  it("starts over on reset", () => {
    const store = useAccountSetupStore;
    store.getState().lookupStarted({ email: "bo@mrv.test", realName: "Bo", setupId: 4 });
    store.getState().reset();
    expect(store.getState()).toMatchObject({ step: { kind: "email" }, setupId: null, email: "" });
  });
});
