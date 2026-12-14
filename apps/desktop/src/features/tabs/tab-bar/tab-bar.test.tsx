import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { createTabsStore } from "../tabs.store";
import { testRegistry } from "../tabs.test-registry";
import { TabBar } from "./tab-bar";

const registry = testRegistry();

/** A first mail tab and `count` message tabs, m0…m(count-1). */
function storeWith(count: number) {
  const store = createTabsStore(registry);
  store.getState().open({ type: "mail", state: { folderId: 105, first: true } });
  for (let i = 0; i < count; i += 1) {
    store.getState().open({ type: "message", state: { messageId: i } }, { background: true });
  }
  return store;
}

const tab = (name: string) => screen.getByRole("tab", { name: new RegExp(`^${name}`) });
const order = () => screen.getAllByRole("tab").map((element) => element.textContent);

// jsdom has no layout. Give every tab a 100px box by its place in the strip,
// so dnd-kit's keyboard sensor has somewhere to move to.
// The tab list gets a box too: dnd-kit keeps a dragged tab inside its parent.
const realRect = Object.getOwnPropertyDescriptor(Element.prototype, "getBoundingClientRect")
  ?.value as (this: Element) => DOMRect;
beforeEach(() => {
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(function (this: Element) {
    const role = this.getAttribute("role");
    if (role === "tablist") {
      return DOMRect.fromRect({ x: 0, y: 0, width: this.children.length * 100, height: 32 });
    }
    if (role !== "tab") return realRect.call(this);
    const index = [...(this.parentElement?.children ?? [])].indexOf(this);
    return DOMRect.fromRect({ x: index * 100, y: 0, width: 100, height: 32 });
  });
});
afterEach(() => {
  vi.restoreAllMocks();
});

describe("TabBar", () => {
  it("shows each tab's title, the active one selected", () => {
    render(<TabBar store={storeWith(2)} registry={registry} />);
    expect(order()).toEqual(["Mail", "m0", "m1"]);
    expect(tab("Mail")).toHaveAttribute("aria-selected", "true");
    expect(tab("Mail")).toHaveAttribute("tabindex", "0");
    expect(tab("Mail")).not.toHaveAttribute("aria-disabled");
  });

  it("closes a tab on middle-click and with its × button, never the first mail tab", () => {
    render(<TabBar store={storeWith(2)} registry={registry} />);
    fireEvent(tab("m0"), new MouseEvent("auxclick", { bubbles: true, button: 1 }));
    expect(order()).toEqual(["Mail", "m1"]);
    fireEvent.click(within(tab("m1")).getByRole("button", { name: "Close m1" }));
    expect(order()).toEqual(["Mail"]);
    fireEvent(tab("Mail"), new MouseEvent("auxclick", { bubbles: true, button: 1 }));
    expect(order()).toEqual(["Mail"]);
    expect(within(tab("Mail")).queryByRole("button")).not.toBeInTheDocument();
  });

  it("selects a tab on click, and moves focus with Left and Right", () => {
    render(<TabBar store={storeWith(2)} registry={registry} />);
    fireEvent.click(tab("m1"));
    expect(tab("m1")).toHaveAttribute("aria-selected", "true");
    tab("m1").focus();
    fireEvent.keyDown(tab("m1"), { key: "ArrowLeft" });
    expect(tab("m0")).toHaveFocus();
  });

  // test_tab_reorder_tabbar, with the keyboard: lift m0, move it right twice, drop.
  it("reorders with the keyboard and selects the dropped tab", async () => {
    const store = storeWith(4);
    render(<TabBar store={store} registry={registry} />);
    const lifted = tab("m0");
    lifted.focus();
    const key = async (code: string) => {
      await act(async () => {
        fireEvent.keyDown(document.activeElement ?? lifted, {
          code,
          key: code === "Space" ? " " : code,
        });
        await new Promise((resolve) => setTimeout(resolve, 0));
      });
    };
    await key("Space");
    await key("ArrowRight");
    await key("ArrowRight");
    await key("Space");
    expect(order()).toEqual(["Mail", "m1", "m2", "m0", "m3"]);
    expect(tab("m0")).toHaveAttribute("aria-selected", "true");
  });

  it("can't lift the first mail tab", async () => {
    render(<TabBar store={storeWith(1)} registry={registry} />);
    tab("Mail").focus();
    await act(async () => {
      fireEvent.keyDown(tab("Mail"), { code: "Space", key: " " });
      fireEvent.keyDown(tab("Mail"), { code: "ArrowRight", key: "ArrowRight" });
      fireEvent.keyDown(tab("Mail"), { code: "Space", key: " " });
      await new Promise((resolve) => setTimeout(resolve, 0));
    });
    expect(order()).toEqual(["Mail", "m0"]);
  });
});
