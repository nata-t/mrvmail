import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { createHandlerSlot } from "./handler-slot";

describe("handler slot", () => {
  it("holds the handler of the mounted, enabled provider only", () => {
    const slot = createHandlerSlot<string>();
    function Provider({ value, enabled }: { value: string; enabled: boolean }) {
      slot.useProvide(value, enabled);
      return null;
    }
    const view = render(<Provider value="hidden tab" enabled={false} />);
    expect(slot.get()).toBeNull();
    view.rerender(<Provider value="active tab" enabled />);
    expect(slot.get()).toBe("active tab");
    view.unmount();
    expect(slot.get()).toBeNull();
  });
});
