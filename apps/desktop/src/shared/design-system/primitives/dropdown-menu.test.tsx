import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuTrigger,
} from "./dropdown-menu";

function renderMenu(onReply = vi.fn()) {
  render(
    <DropdownMenu>
      <DropdownMenuTrigger>Actions</DropdownMenuTrigger>
      <DropdownMenuContent>
        <DropdownMenuLabel>Message</DropdownMenuLabel>
        <DropdownMenuItem onSelect={onReply}>
          Reply <DropdownMenuShortcut>R</DropdownMenuShortcut>
        </DropdownMenuItem>
        <DropdownMenuItem>Forward</DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem variant="danger">Delete</DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>,
  );
  const trigger = screen.getByRole("button", { name: "Actions" });
  fireEvent.keyDown(trigger, { key: "Enter" });
  return trigger;
}

describe("DropdownMenu", () => {
  it("opens from the keyboard with 36px items, a label and a separator", () => {
    renderMenu();
    const menu = screen.getByRole("menu");
    expect(menu).toHaveClass("z-(--z-popover)", "shadow-popover");
    expect(screen.getByRole("menuitem", { name: /Reply/ })).toHaveClass("h-(--menu-item-height)");
    expect(screen.getByRole("separator")).toHaveClass("bg-border-subtle");
    expect(screen.getByRole("menuitem", { name: "Delete" })).toHaveAttribute(
      "data-variant",
      "danger",
    );
  });

  it("moves between items with the arrow keys and selects with Enter", async () => {
    const onReply = vi.fn();
    renderMenu(onReply);
    const reply = screen.getByRole("menuitem", { name: /Reply/ });
    await waitFor(() => {
      expect(reply).toHaveFocus();
    });
    fireEvent.keyDown(reply, { key: "ArrowDown" });
    await waitFor(() => {
      expect(screen.getByRole("menuitem", { name: "Forward" })).toHaveFocus();
    });
    fireEvent.keyDown(document.activeElement ?? document.body, { key: "ArrowUp" });
    await waitFor(() => {
      expect(reply).toHaveFocus();
    });
    fireEvent.keyDown(reply, { key: "Enter" });
    expect(onReply).toHaveBeenCalledOnce();
  });

  it("closes with Escape and returns focus to the trigger", async () => {
    const trigger = renderMenu();
    fireEvent.keyDown(screen.getByRole("menu"), { key: "Escape" });
    await waitFor(() => {
      expect(screen.queryByRole("menu")).not.toBeInTheDocument();
    });
    expect(trigger).toHaveFocus();
  });
});
