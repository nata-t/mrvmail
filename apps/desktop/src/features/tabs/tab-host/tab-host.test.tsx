import { act, fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { z } from "zod";

import { createTabRegistry, restoreWith } from "../tab-registry";
import { createTabsStore } from "../tabs.store";
import { TabHost } from "./tab-host";

const pageState = z.object({ name: z.string() });

/** A tab type whose page has a scrolling list and a text field. */
function registryWithPages() {
  const registry = createTabRegistry();
  registry.register({
    type: "page",
    canClose: () => true,
    title: (state: z.infer<typeof pageState>) => state.name,
    icon: "file",
    persist: (state) => state,
    restore: restoreWith(pageState),
    render: ({ state }) => (
      <div data-testid={`scroller-${state.name}`} className="h-20 overflow-y-auto">
        <label>
          {state.name} notes
          <input />
        </label>
      </div>
    ),
  });
  return registry;
}

function setup() {
  const registry = registryWithPages();
  const store = createTabsStore(registry);
  store.getState().open({ type: "page", state: { name: "inbox" } });
  store.getState().open({ type: "page", state: { name: "draft" } }, { background: true });
  render(<TabHost store={store} registry={registry} />);
  const [inbox, draft] = store.getState().tabs.map((tab) => tab.id);
  return { store, inbox: inbox ?? "", draft: draft ?? "" };
}

describe("TabHost", () => {
  it("keeps every tab mounted and shows only the active one", () => {
    setup();
    const panels = screen.getAllByRole("tabpanel", { hidden: true });
    expect(panels).toHaveLength(2);
    expect(panels[0]).toBeVisible();
    expect(panels[1]).not.toBeVisible();
  });

  it("keeps a tab's scroll position and typed text across a switch", () => {
    const { store, inbox, draft } = setup();
    const scroller = screen.getByTestId("scroller-inbox");
    scroller.scrollTop = 120;
    fireEvent.change(screen.getByLabelText("inbox notes"), { target: { value: "half written" } });
    act(() => {
      store.getState().switchTo(draft);
    });
    act(() => {
      store.getState().switchTo(inbox);
    });
    expect(screen.getByTestId("scroller-inbox")).toBe(scroller);
    expect(scroller.scrollTop).toBe(120);
    expect(screen.getByLabelText("inbox notes")).toHaveValue("half written");
  });

  it("puts focus back where it was in a tab", () => {
    const { store, inbox, draft } = setup();
    screen.getByLabelText("inbox notes").focus();
    act(() => {
      store.getState().switchTo(draft);
    });
    screen.getByLabelText("draft notes", { selector: "input" }).focus();
    act(() => {
      store.getState().switchTo(inbox);
    });
    expect(screen.getByLabelText("inbox notes")).toHaveFocus();
  });
});
