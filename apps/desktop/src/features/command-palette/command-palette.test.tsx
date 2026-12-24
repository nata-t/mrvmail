import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";

import { emptyTabs, registerTabCommands, tabRegistry, useTabsStore } from "@/features/tabs";
import { firstMailTab, mailTabType } from "@/features/three-pane";
import { commandRegistry } from "@/shared/keyboard";
import { renderWithCore } from "@/test/render-with-core";

import { CommandPalette } from "./command-palette";
import { usePaletteStore } from "./command-palette.store";

tabRegistry.register(mailTabType);
registerTabCommands();

function mailState() {
  return useTabsStore.getState().tabs[0]?.state as typeof firstMailTab;
}

beforeEach(() => {
  useTabsStore.getState().replace(emptyTabs);
  useTabsStore.getState().open({ type: mailTabType.type, state: firstMailTab });
  usePaletteStore.getState().setOpen(false);
});

async function openPalette() {
  renderWithCore(
    <>
      <button type="button">before</button>
      <CommandPalette />
    </>,
  );
  screen.getByRole("button", { name: "before" }).focus();
  act(() => {
    usePaletteStore.getState().setOpen(true);
  });
  return screen.findByRole("combobox");
}

describe("CommandPalette", () => {
  it("goes to a folder: type 'arch', press Enter, and Archives is selected", async () => {
    const input = await openPalette();
    await screen.findByRole("option", { name: /^Archives — me@larkspur/ });
    fireEvent.change(input, { target: { value: "arch" } });
    fireEvent.keyDown(input, { key: "Enter" });
    await waitFor(() => {
      expect(mailState()).toMatchObject({ folderId: 106, folderName: "Archives" });
    });
    expect(usePaletteStore.getState().open).toBe(false);
  });

  it("lists commands with their keys, and runs the one chosen", async () => {
    useTabsStore
      .getState()
      .open({ type: mailTabType.type, state: { ...firstMailTab, first: false } });
    await openPalette();
    const close = await screen.findByRole("option", { name: /Close tab/ });
    expect(close).toHaveTextContent("Ctrl W");
    fireEvent.click(close);
    expect(useTabsStore.getState().tabs).toHaveLength(1);
  });

  it("shows the commands last run from it on top, newest first", async () => {
    await openPalette();
    fireEvent.click(await screen.findByRole("option", { name: /^Next tab/ }));
    act(() => {
      usePaletteStore.getState().setOpen(true);
    });
    fireEvent.click(await screen.findByRole("option", { name: /^Previous tab/ }));
    act(() => {
      usePaletteStore.getState().setOpen(true);
    });
    const recent = await screen.findByRole("group", { name: "Recent" });
    await waitFor(() => {
      expect(
        within(recent)
          .getAllByRole("option")
          .map((o) => o.textContent),
      ).toEqual([expect.stringMatching(/^Previous tab/), expect.stringMatching(/^Next tab/)]);
    });
    const groups = screen.getAllByRole("group");
    expect(groups[0]).toBe(recent);
  });

  it("leaves key-only commands out, and finds commands by their keywords", async () => {
    commandRegistry.register({
      id: "test.theme",
      title: "Toggle theme",
      group: "View",
      keywords: ["dark"],
      run: () => undefined,
    });
    const input = await openPalette();
    await screen.findByRole("option", { name: /Close tab/ });
    expect(screen.queryByRole("option", { name: /Go to tab 3/ })).not.toBeInTheDocument();
    fireEvent.change(input, { target: { value: "dark" } });
    await waitFor(() => {
      expect(screen.getAllByRole("option")[0]).toHaveTextContent("Toggle theme");
    });
  });

  it("lists the open tabs", async () => {
    await openPalette();
    expect(await screen.findByRole("option", { name: "Mail" })).toBeInTheDocument();
  });

  it("closes on Escape and puts focus back", async () => {
    const input = await openPalette();
    fireEvent.keyDown(input, { key: "Escape" });
    await waitFor(() => {
      expect(screen.queryByRole("combobox")).not.toBeInTheDocument();
    });
    await waitFor(() => {
      expect(screen.getByRole("button", { name: "before" })).toHaveFocus();
    });
  });
});
