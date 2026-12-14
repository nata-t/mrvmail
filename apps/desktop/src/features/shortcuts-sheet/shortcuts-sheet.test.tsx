import { act, render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { createCommandRegistry, createShortcutRegistry, DEFAULT_KEYMAP } from "@/shared/keyboard";

import { ShortcutList } from "./shortcut-list/shortcut-list";
import { registerShortcutsSheetCommands } from "./shortcuts-sheet.commands";
import { ShortcutsSheet } from "./shortcuts-sheet";

function registry() {
  const commands = createCommandRegistry();
  const add = (id: string, title: string, group: string) => {
    commands.register({ id, title, group, run: () => undefined });
  };
  add("tabs.close", "Close tab", "Tabs");
  add("list.nextUnread", "Next unread message", "Messages");
  add("layout.toggleReader", "Show or hide the reader", "Layout");
  add("layout.toggleSidebar", "Show or hide the sidebar", "Layout");
  return commands;
}

describe("ShortcutList", () => {
  it("lists commands with keys by group, every key shown", () => {
    render(
      <ShortcutList commands={registry()} shortcuts={createShortcutRegistry(DEFAULT_KEYMAP)} />,
    );
    const tabs = screen.getByRole("region", { name: "Tabs" });
    expect(within(tabs).getByText("Close tab")).toBeInTheDocument();
    expect(within(tabs).getByText("Ctrl W")).toBeInTheDocument();
    expect(within(tabs).getByText("Ctrl F4")).toBeInTheDocument();
    expect(screen.getByRole("region", { name: "Messages" })).toHaveTextContent("N");
    expect(screen.getByRole("region", { name: "Layout" })).toHaveTextContent("F8");
  });

  it("leaves out commands without keys", () => {
    render(
      <ShortcutList commands={registry()} shortcuts={createShortcutRegistry(DEFAULT_KEYMAP)} />,
    );
    expect(screen.queryByText("Show or hide the sidebar")).not.toBeInTheDocument();
  });
});

describe("ShortcutsSheet", () => {
  it("opens from the shortcuts.show command", () => {
    const commands = createCommandRegistry();
    registerShortcutsSheetCommands(commands);
    render(<ShortcutsSheet />);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    act(() => {
      commands.run("shortcuts.show", { contexts: [] });
    });
    expect(screen.getByRole("dialog", { name: "Keyboard shortcuts" })).toBeInTheDocument();
  });
});
