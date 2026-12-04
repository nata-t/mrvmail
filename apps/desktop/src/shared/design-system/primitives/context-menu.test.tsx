import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuTrigger,
} from "./context-menu";

function renderMenu() {
  render(
    <ContextMenu>
      <ContextMenuTrigger>A message</ContextMenuTrigger>
      <ContextMenuContent>
        <ContextMenuItem>Mark as unread</ContextMenuItem>
        <ContextMenuItem>Star</ContextMenuItem>
      </ContextMenuContent>
    </ContextMenu>,
  );
  fireEvent.contextMenu(screen.getByText("A message"));
  return screen.getByRole("menu");
}

describe("ContextMenu", () => {
  it("opens on right-click with the shared menu look", () => {
    expect(renderMenu()).toHaveClass("z-(--z-popover)", "rounded-md", "p-1.5");
  });

  it("moves with the arrow keys and closes with Escape", async () => {
    const menu = renderMenu();
    fireEvent.keyDown(menu, { key: "ArrowDown" });
    await waitFor(() => {
      expect(screen.getByRole("menuitem", { name: "Mark as unread" })).toHaveFocus();
    });
    fireEvent.keyDown(document.activeElement ?? menu, { key: "ArrowDown" });
    await waitFor(() => {
      expect(screen.getByRole("menuitem", { name: "Star" })).toHaveFocus();
    });
    fireEvent.keyDown(document.activeElement ?? menu, { key: "Escape" });
    await waitFor(() => {
      expect(screen.queryByRole("menu")).not.toBeInTheDocument();
    });
  });
});
