import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { createCommandRegistry } from "./command-registry";
import { createShortcutRegistry } from "./shortcut-registry";
import type { ShortcutContext } from "./shortcut.types";
import { useGlobalShortcuts } from "./use-global-shortcuts";

function setup(tab: ShortcutContext | null = "mail") {
  const ran: string[] = [];
  const commands = createCommandRegistry();
  for (const id of ["list.nextUnread", "palette.open", "tree.thing"]) {
    commands.register({ id, title: id, group: "Test", run: () => ran.push(id) });
  }
  const shortcuts = createShortcutRegistry([
    { commandId: "list.nextUnread", keys: ["N"], context: "mail", source: "test" },
    { commandId: "palette.open", keys: ["Ctrl+K"], context: "global", source: "test" },
    { commandId: "tree.thing", keys: ["T"], context: "tree", source: "test" },
  ]);
  function Shell() {
    useGlobalShortcuts({ tabContext: () => tab, shortcuts, commands });
    return (
      <>
        <label>
          Search
          <input />
        </label>
        <div role="tree" tabIndex={0} data-shortcut-context="tree">
          folders
        </div>
      </>
    );
  }
  render(<Shell />);
  return ran;
}

describe("useGlobalShortcuts", () => {
  it("runs a shortcut pressed outside text fields", () => {
    const ran = setup();
    fireEvent.keyDown(document.body, { key: "n" });
    expect(ran).toEqual(["list.nextUnread"]);
  });

  it("lets 'n' type into a text field instead of moving the selection", () => {
    const ran = setup();
    fireEvent.keyDown(screen.getByLabelText("Search"), { key: "n" });
    expect(ran).toEqual([]);
  });

  it("still runs chords from a text field", () => {
    const ran = setup();
    fireEvent.keyDown(screen.getByLabelText("Search"), { key: "k", ctrlKey: true });
    expect(ran).toEqual(["palette.open"]);
  });

  it("uses the tab's context and the focused region's", () => {
    const ran = setup("message");
    fireEvent.keyDown(document.body, { key: "n" });
    fireEvent.keyDown(screen.getByRole("tree"), { key: "t" });
    expect(ran).toEqual(["tree.thing"]);
  });

  it("leaves keys a component already handled", () => {
    const ran = setup();
    const event = new KeyboardEvent("keydown", { key: "n", bubbles: true, cancelable: true });
    event.preventDefault();
    window.dispatchEvent(event);
    expect(ran).toEqual([]);
  });
});
