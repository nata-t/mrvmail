import { describe, expect, it } from "vitest";
import { z } from "zod";

import { createTabRegistry, restoreWith, type TabTypeDefinition } from "./tab-registry";

const messageState = z.object({ messageId: z.number() });
type MessageState = z.infer<typeof messageState>;

function messageTab(
  overrides: Partial<TabTypeDefinition<MessageState>> = {},
): TabTypeDefinition<MessageState> {
  return {
    type: "message",
    canClose: () => true,
    title: (state) => `Message ${String(state.messageId)}`,
    icon: "mail",
    render: () => null,
    persist: (state) => state,
    restore: restoreWith(messageState),
    ...overrides,
  };
}

describe("tab registry", () => {
  it("finds a registered type by name", () => {
    const registry = createTabRegistry();
    registry.register(messageTab());
    expect(registry.get("message")?.title({ messageId: 7 })).toBe("Message 7");
    expect(registry.get("calendar")).toBeUndefined();
  });

  it("ignores a second registration of the same type", () => {
    const registry = createTabRegistry();
    registry.register(messageTab());
    registry.register(messageTab({ title: () => "replaced" }));
    expect(registry.all()).toHaveLength(1);
    expect(registry.get("message")?.title({ messageId: 1 })).toBe("Message 1");
  });

  it("knows the default type", () => {
    const registry = createTabRegistry();
    registry.register(messageTab());
    expect(registry.defaultType()).toBeUndefined();
    registry.register(messageTab({ type: "mail", isDefault: true }));
    expect(registry.defaultType()?.type).toBe("mail");
  });
});

describe("restoreWith", () => {
  it("returns state that fits the schema, and null for anything else", () => {
    const restore = restoreWith(messageState);
    expect(restore({ messageId: 3 })).toEqual({ messageId: 3 });
    expect(restore({ messageId: "3" })).toBeNull();
    expect(restore("BAD SESSION FILE")).toBeNull();
    expect(restore(undefined)).toBeNull();
  });
});
