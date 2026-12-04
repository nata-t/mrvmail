import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import {
  Command,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandShortcut,
} from "./command";

function renderCommand(onCompose = vi.fn()) {
  render(
    <Command label="Commands">
      <CommandInput placeholder="Search commands" />
      <CommandList>
        <CommandGroup heading="Mail">
          <CommandItem onSelect={onCompose}>
            Compose <CommandShortcut>C</CommandShortcut>
          </CommandItem>
          <CommandItem>Select all</CommandItem>
        </CommandGroup>
      </CommandList>
    </Command>,
  );
  return screen.getByRole("combobox");
}

describe("Command", () => {
  it("selects the first item, moves with the arrow keys and runs with Enter", async () => {
    const onCompose = vi.fn();
    const input = renderCommand(onCompose);
    const compose = screen.getByRole("option", { name: /Compose/ });
    await waitFor(() => {
      expect(compose).toHaveAttribute("data-selected", "true");
    });
    fireEvent.keyDown(input, { key: "ArrowDown" });
    await waitFor(() => {
      expect(screen.getByRole("option", { name: "Select all" })).toHaveAttribute(
        "data-selected",
        "true",
      );
    });
    fireEvent.keyDown(input, { key: "ArrowUp" });
    fireEvent.keyDown(input, { key: "Enter" });
    await waitFor(() => {
      expect(onCompose).toHaveBeenCalledOnce();
    });
  });

  it("uses the palette sizes and the faint shortcut", () => {
    renderCommand();
    expect(screen.getByRole("option", { name: /Compose/ })).toHaveClass(
      "h-(--menu-item-height)",
      "data-[selected=true]:bg-surface-hover",
    );
    expect(screen.getByText("C")).toHaveClass("text-text-faint");
  });
});
